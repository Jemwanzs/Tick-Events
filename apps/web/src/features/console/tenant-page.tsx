import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiAsk } from '../../shared/api/client';
import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { useAttempt } from '../account/problem';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  consoleKey,
  tenantHistoryQuery,
  tenantQuery,
  type TenantOwner,
  type TenantProfile,
} from './queries';
import { RecordHistory } from './record-history';
import { ConsoleRefusal, ConsoleUnread } from './refusal';
import { tenantSteps } from './tenant-change-page';
import { mayInviteOwner } from './tenant-create-page';
import { TENANTS_PERMISSION, TenantState } from './tenants-page';
import { useConsole } from './use-console';
import { suspensionName } from './words';

const REVEAL_PERMISSION = 'platform.users.reveal';

/** The API's own limit for a reason. */
const LONGEST_REASON = 1000;

/** Organizer 360: one workspace, in the tabs that have a source so far (D-198). */
export function TenantPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(TENANTS_PERMISSION);
  const { data, error, refetch } = useQuery({ ...tenantQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.tenants')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.tenants')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const { tenant } = data;
  const steps = tenantSteps(tenant, may);
  const actions = steps.length > 0 && (
    <div className="cluster">
      {steps.map((step) => (
        <ButtonLink
          key={step}
          to={`${consoleBase}/tenants/${tenant.id}/${step}`}
          variant="secondary"
        >
          {tc(`console.tenantChange.${step}.title`)}
        </ButtonLink>
      ))}
    </div>
  );
  return (
    <ConsolePage title={tenant.name} actions={actions}>
      <p>
        <TextLink to={`${consoleBase}/tenants`}>{tc('console.tenants.back')}</TextLink>
      </p>
      {data.ownerInvitation && <AwaitingOwner profile={data} />}
      {data.requestId && (
        <InlineAlert tone="info" title={tc('console.tenant.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${data.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      )}
      <Tabs
        label={tc('console.tenant.sections')}
        items={[
          {
            id: 'overview',
            label: tc('console.tenant.overview'),
            content: <Overview profile={data} />,
          },
          {
            id: 'people',
            label: tc('console.tenant.people'),
            content: <PeopleAndAccess profile={data} />,
          },
          {
            id: 'activity',
            label: tc('console.tenant.activity'),
            content: (
              <RecordHistory
                query={tenantHistoryQuery(person, tenant.id)}
                title={tc('console.tenant.activity')}
                empty={tc('console.tenant.activityNone')}
              />
            ),
          },
        ]}
      />
    </ConsolePage>
  );
}

/**
 * A workspace staff set up, waiting for the invited person to accept and become its
 * owner (D-291). The address is masked; inviting again can correct it.
 */
function AwaitingOwner({ profile }: { profile: TenantProfile }): ReactNode {
  const { may } = useConsole();
  const invitation = profile.ownerInvitation;
  if (!invitation) return null;
  const { expired } = invitation;
  const mayInvite = mayInviteOwner(profile, may);
  return (
    <InlineAlert
      tone={expired ? 'warning' : 'info'}
      title={tc(expired ? 'console.tenant.ownerInvitationExpired' : 'console.tenant.awaitingOwner')}
    >
      <div className="stack">
        <DescriptionList
          items={[
            { label: tc('console.tenant.invitedAddress'), value: invitation.email },
            { label: tc('console.tenant.invitedAt'), value: <Moment at={invitation.sentAt} /> },
            {
              label: tc('console.tenant.invitationExpires'),
              value: <Moment at={invitation.expiresAt} />,
            },
          ]}
        />
        {mayInvite && (
          <div>
            <ButtonLink
              to={`${consoleBase}/tenants/${profile.tenant.id}/owner-invitation`}
              variant="secondary"
            >
              {tc('console.tenantCreate.invite.title')}
            </ButtonLink>
          </div>
        )}
      </div>
    </InlineAlert>
  );
}

function Overview({ profile: { tenant, suspension } }: { profile: TenantProfile }): ReactNode {
  return (
    <DescriptionList
      items={[
        { label: tc('console.tenant.reference'), value: <code>{tenant.id}</code> },
        { label: tc('console.tenants.state'), value: <TenantState state={tenant.state} /> },
        ...(suspension
          ? [
              {
                label: tc('console.tenant.suspension'),
                value: suspensionName(suspension.kind),
              },
              {
                label: tc('console.tenant.suspendedSince'),
                value: <Moment at={suspension.since} />,
              },
            ]
          : []),
        {
          label: tc('console.tenants.owner'),
          value: tenant.owner?.name ?? tc('console.tenants.noOwner'),
        },
        { label: tc('console.tenants.members'), value: tenant.members },
        { label: tc('console.tenants.created'), value: <Moment at={tenant.createdAt} /> },
        {
          label: tc('console.tenants.lastActive'),
          value: tenant.lastActiveAt ? (
            <Moment at={tenant.lastActiveAt} />
          ) : (
            tc('console.tenants.never')
          ),
        },
      ]}
    />
  );
}

function PeopleAndAccess({ profile }: { profile: TenantProfile }): ReactNode {
  const { people, owners, tenant } = profile;
  return (
    <div className="stack">
      <DescriptionList
        items={[
          { label: tc('console.tenant.active'), value: people.active },
          { label: tc('console.tenant.suspended'), value: people.suspended },
          { label: tc('console.tenant.owners'), value: people.owners },
          { label: tc('console.tenant.administrators'), value: people.administrators },
          { label: tc('console.tenant.invitations'), value: people.invitations },
        ]}
      />
      <section className="stack measure" aria-labelledby="tenant-owners">
        <h2 id="tenant-owners">{tc('console.tenant.owners')}</h2>
        {owners.length === 0 ? (
          <p>{tc('console.tenants.noOwner')}</p>
        ) : (
          <ul className="stack">
            {owners.map((owner) => (
              <OwnerItem key={owner.id} tenant={tenant.id} owner={owner} />
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}

/**
 * An owner with their address masked. Someone allowed may see it in full, for a
 * reason that is recorded; it is kept only while the page is open.
 */
function OwnerItem({ tenant, owner }: { tenant: string; owner: TenantOwner }): ReactNode {
  const { may } = useConsole();
  const [revealed, setRevealed] = useState<string>();
  const [isAsking, setAsking] = useState(false);
  return (
    <li className="grid gap-1">
      <strong>{owner.name}</strong>
      <DescriptionList
        items={[
          { label: tc('console.tenant.address'), value: revealed ?? owner.email },
          { label: tc('console.tenant.ownerSince'), value: <Moment at={owner.since} /> },
        ]}
      />
      {may(REVEAL_PERMISSION) && !revealed && (
        <div>
          <Button
            variant="secondary"
            onClick={() => {
              setAsking(true);
            }}
          >
            {tc('console.tenant.reveal')}
          </Button>
        </div>
      )}
      <Dialog
        title={tc('console.tenant.revealTitle', { name: owner.name })}
        isOpen={isAsking}
        onOpenChange={setAsking}
      >
        {(close) => (
          <RevealForm
            tenant={tenant}
            owner={owner.id}
            onRevealed={(email) => {
              setRevealed(email);
              close();
            }}
          />
        )}
      </Dialog>
    </li>
  );
}

const reasonSchema = v.object({
  reason: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(1, tc('console.tenant.problems.reason')),
    v.maxLength(LONGEST_REASON, tc('console.tenant.problems.tooLong')),
  ),
});

function RevealForm({
  tenant,
  owner,
  onRevealed,
}: {
  tenant: string;
  owner: string;
  onRevealed: (email: string) => void;
}): ReactNode {
  const { person } = useConsole();
  const client = useQueryClient();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(reasonSchema, { reason: '' });
  return (
    <Form
      form={form}
      onValid={({ reason }) =>
        attempt(async () => {
          const { email } = await apiAsk(
            'post',
            ['/api/v1/staff/tenants/{id}/owner-email', tenant],
            (body) => typeof body.email === 'string',
            { owner, reason },
          );
          // The activity tab now has a record of it.
          void client.invalidateQueries({ queryKey: [...consoleKey(person), 'tenants', tenant] });
          onRevealed(email);
        })
      }
    >
      <p>{tc('console.tenant.revealLead')}</p>
      <TextField
        name="reason"
        label={tc('console.tenant.reason')}
        description={tc('console.tenant.reasonHint')}
        autoComplete="off"
      />
      {error !== undefined && <ConsoleRefusal error={error} />}
      <div>
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={tc('console.tenant.revealing')}
        >
          {tc('console.tenant.revealSubmit')}
        </Button>
      </div>
    </Form>
  );
}
