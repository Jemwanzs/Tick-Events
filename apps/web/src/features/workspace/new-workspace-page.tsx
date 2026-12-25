import { useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import * as v from 'valibot';

import { apiAsk } from '../../shared/api/client';
import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { requiredText } from '../../shared/forms/schemas';
import { t } from '../../shared/i18n';
import { tw } from '../../shared/i18n/workspace';
import { PageHeader } from '../../shared/layout/page-header';
import { Main } from '../../shared/page';
import { Button } from '../../shared/ui/button';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useAccount } from '../account/use-account';
import { LONGEST_NAME, showProblems } from './form-problems';
import { workspacesKey } from './queries';
import { Refusal } from './refusal';
import { SecondStepFirst } from './second-step-first';

export function NewWorkspacePage(): ReactNode {
  const { id: person } = useAccount();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(
    v.object({ name: requiredText(tw('workspace.problems.name'), LONGEST_NAME) }),
    { name: '' },
  );
  const title = tw('workspace.create.title');
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader
          title={title}
          crumbs={[{ label: tw('workspace.list.title'), to: '/workspaces' }]}
          description={<p>{tw('workspace.create.lead')}</p>}
        />
        <SecondStepFirst>
          <Form
            form={form}
            onValid={({ name }) =>
              attempt(async () => {
                let created;
                try {
                  created = await apiAsk(
                    'post',
                    '/api/v1/workspaces',
                    (body) => typeof body.id === 'string',
                    { name },
                  );
                } catch (reason) {
                  if (showProblems(form, reason)) return;
                  throw reason;
                }
                void client.invalidateQueries({ queryKey: workspacesKey(person) });
                showToast(tw('workspace.create.done', { name }), 'success');
                await navigate(`/workspaces/${created.id}`);
              })
            }
          >
            <TextField
              name="name"
              label={tw('workspace.create.name')}
              description={tw('workspace.create.nameHint')}
              autoComplete="organization"
            />
            {error !== undefined && <Refusal error={error} />}
            <Button
              type="submit"
              isPending={form.formState.isSubmitting}
              pendingLabel={tw('workspace.create.sending')}
            >
              {tw('workspace.create.submit')}
            </Button>
          </Form>
        </SecondStepFirst>
      </div>
    </Main>
  );
}
