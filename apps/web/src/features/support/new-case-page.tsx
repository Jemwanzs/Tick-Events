import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiAsk } from '../../shared/api/client';
import { SelectField, TextAreaField, TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { requiredText } from '../../shared/forms/schemas';
import { t } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import { PageHeader } from '../../shared/layout/page-header';
import { Main } from '../../shared/page';
import { Button } from '../../shared/ui/button';
import { showToast } from '../../shared/ui/toast';
import { Problem, useAttempt } from '../account/problem';
import { useAccount } from '../account/use-account';
import { workspacesQuery } from '../workspace/queries';
import { supportKey } from './queries';
import { CATEGORIES, categoryText } from './words';

/** The longest subject and message the API keeps (D-329). */
export const LONGEST_SUBJECT = 150;
export const LONGEST_MESSAGE = 5000;

/** Opens a support case with its first message, about one of the person's workspaces or none. */
export function NewCasePage(): ReactNode {
  const { id: person } = useAccount();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { error, attempt } = useAttempt();
  // The person's own workspaces, whatever their state: a suspended one may be the reason.
  const workspaces = useQuery(workspacesQuery(person));
  const form = useSchemaForm(
    v.object({
      category: requiredText(ta('account.support.problems.category')),
      subject: requiredText(ta('account.support.problems.subject'), LONGEST_SUBJECT),
      body: requiredText(ta('account.support.problems.body'), LONGEST_MESSAGE),
      workspace: v.string(),
    }),
    { category: '', subject: '', body: '', workspace: '' },
  );
  const title = ta('account.support.open.title');
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader
          title={title}
          crumbs={[{ label: ta('account.support.title'), to: '/account/support' }]}
          description={<p>{ta('account.support.open.lead')}</p>}
        />
        <Form
          form={form}
          onValid={(values) =>
            attempt(async () => {
              let opened;
              try {
                opened = await apiAsk(
                  'post',
                  '/api/v1/support/cases',
                  (body) => typeof body.id === 'string',
                  {
                    category: values.category,
                    subject: values.subject,
                    body: values.body,
                    workspaceId: values.workspace || null,
                  },
                );
              } catch (reason) {
                if (
                  reason instanceof ApiError &&
                  reason.fields.some(({ field }) => field === 'workspaceId')
                ) {
                  form.setError('workspace', {
                    type: 'server',
                    message: ta('account.support.problems.workspace'),
                  });
                  return;
                }
                throw reason;
              }
              void client.invalidateQueries({ queryKey: supportKey(person) });
              showToast(ta('account.support.open.done'), 'success');
              await navigate(`/account/support/${opened.id}`);
            })
          }
        >
          <SelectField
            name="category"
            label={ta('account.support.open.category')}
            placeholder={ta('account.support.open.categoryPlaceholder')}
            options={CATEGORIES.map((category) => ({
              value: category,
              label: categoryText(category),
            }))}
          />
          <TextField
            name="subject"
            label={ta('account.support.open.subject')}
            description={ta('account.support.open.subjectHint')}
          />
          <TextAreaField
            name="body"
            label={ta('account.support.open.body')}
            description={ta('account.support.open.bodyHint')}
            rows={8}
            maxLength={LONGEST_MESSAGE}
          />
          {workspaces.data && workspaces.data.items.length > 0 && (
            <SelectField
              name="workspace"
              label={ta('account.support.open.workspace')}
              description={ta('account.support.open.workspaceHint')}
              placeholder={ta('account.support.open.noWorkspace')}
              options={workspaces.data.items.map((one) => ({ value: one.id, label: one.name }))}
              isOptional
            />
          )}
          {error !== undefined && <Problem error={error} />}
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={ta('account.support.open.sending')}
          >
            {ta('account.support.open.submit')}
          </Button>
        </Form>
      </div>
    </Main>
  );
}
