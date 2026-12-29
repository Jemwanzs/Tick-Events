import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { PEOPLE_PERMISSION, PersonState } from './people-page';
import { personSteps } from './person-change-page';
import {
  consoleKey,
  personHistoryQuery,
  personQuery,
  type PersonProfile,
  type PersonWorkspace,
} from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { REVEAL_PERMISSION, RevealForm } from './reveal-form';
import { TENANTS_PERMISSION, TenantState } from './tenants-page';
import { useConsole } from './use-console';

/**
 * One account: its own state, apart from the workspaces it belongs to, and what staff
 * have done to it (D-292). Changing it happens on pages of their own.
 */
export function PersonPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(PEOPLE_PERMISSION);
  const { data, error, refetch } = useQuery({ ...personQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.people')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.people')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const subject = data.person;
  const steps = personSteps(subject, may);
  const actions = steps.length > 0 && (
    <div className="cluster">
      {steps.map((step) => (
        <ButtonLink
          key={step}
          to={`${consoleBase}/people/${subject.id}/${step === 'signOut' ? 'sign-out' : step}`}
          variant="secondary"
        >
          {tc(`console.personChange.${step}.title`)}
        </ButtonLink>
      ))}
    </div>
  );
  return (
    <ConsolePage title={subject.name} actions={actions}>
      <p>
        <TextLink to={`${consoleBase}/people`}>{tc('console.people.back')}</TextLink>
      </p>
      {subject.staff && (
        <InlineAlert tone="info" title={tc('console.people.staff')}>
          {tc('console.person.staffNote')}
        </InlineAlert>
      )}
      <Tabs
        label={tc('console.person.sections')}
        items={[
          {
            id: 'overview',
            label: tc('console.person.overview'),
            content: <Overview profile={data} />,
          },
          {
            id: 'workspaces',
            label: tc('console.person.workspaces'),
            content: <Workspaces workspaces={data.workspaces} />,
          },
          {
            id: 'legal',
            label: tc('console.person.legal'),
            content: <Acceptances acceptances={data.acceptances} />,
          },
          {
            id: 'activity',
            label: tc('console.person.activity'),
            content: (
              <RecordHistory
                query={personHistoryQuery(person, subject.id)}
                title={tc('console.person.activity')}
                empty={tc('console.person.activityNone')}
              />
            ),
          },
        ]}
      />
    </ConsolePage>
  );
}

function Overview({ profile }: { profile: PersonProfile }): ReactNode {
  const { person: subject, restrictedSince } = profile;
  return (
    <div className="stack">
      <DescriptionList
        items={[
          { label: tc('console.person.reference'), value: <code>{subject.id}</code> },
          {
            label: tc('console.person.identity'),
            value: (
              <span className="grid gap-1">
                <PersonState state={subject.state} />
                <span className="muted">{tc('console.person.identityHint')}</span>
              </span>
            ),
          },
          ...(restrictedSince
            ? [
                {
                  label: tc('console.person.restrictedSince'),
                  value: <Moment at={restrictedSince} />,
                },
              ]
            : []),
          { label: tc('console.person.address'), value: <Address profile={profile} /> },
          {
            label: tc('console.people.verified'),
            value: tc(subject.verified ? 'console.people.on' : 'console.people.off'),
          },
          {
            label: tc('console.people.secondStep'),
            value: tc(subject.secondStep ? 'console.people.on' : 'console.people.off'),
          },
          { label: tc('console.person.passkeys'), value: profile.passkeys },
          { label: tc('console.person.sessions'), value: profile.sessions },
          { label: tc('console.people.registered'), value: <Moment at={subject.registeredAt} /> },
          {
            label: tc('console.people.lastActive'),
            value: subject.lastActiveAt ? (
              <Moment at={subject.lastActiveAt} />
            ) : (
              tc('console.people.never')
            ),
          },
        ]}
      />
    </div>
  );
}

/**
 * The masked address. Someone allowed may see it in full, for a reason that is
 * recorded; it is kept only while the page is open.
 */
function Address({ profile }: { profile: PersonProfile }): ReactNode {
  const { may, person } = useConsole();
  const client = useQueryClient();
  const [revealed, setRevealed] = useState<string>();
  const [isAsking, setAsking] = useState(false);
  const subject = profile.person;
  return (
    <span className="cluster">
      <span>{revealed ?? subject.email}</span>
      {may(REVEAL_PERMISSION) && !revealed && (
        <Button
          variant="secondary"
          onClick={() => {
            setAsking(true);
          }}
        >
          {tc('console.person.reveal')}
        </Button>
      )}
      <Dialog
        title={tc('console.person.revealTitle', { name: subject.name })}
        isOpen={isAsking}
        onOpenChange={setAsking}
      >
        {(close) => (
          <RevealForm
            lead={tc('console.person.revealLead')}
            hint={tc('console.person.reasonHint')}
            reveal={async (reason) => {
              const { email } = await apiAsk(
                'post',
                ['/api/v1/staff/people/{id}/email', subject.id],
                (body) => typeof body.email === 'string',
                { reason },
              );
              // The activity tab now has a record of it.
              void client.invalidateQueries({
                queryKey: [...consoleKey(person), 'people', subject.id],
              });
              return email;
            }}
            onRevealed={(email) => {
              setRevealed(email);
              close();
            }}
          />
        )}
      </Dialog>
    </span>
  );
}

function membershipName(status: string): string {
  return knownText(`console.person.membership.${status}`) ?? tc('console.person.membership.other');
}

function roleName({ owner, administrator }: PersonWorkspace): string {
  if (owner) return tc('console.person.role.owner');
  if (administrator) return tc('console.person.role.administrator');
  return tc('console.person.role.member');
}

type Acceptance = PersonProfile['acceptances'][number];

const ways: Record<string, string> = {
  registration: tc('console.person.legalWay.registration'),
  prompt: tc('console.person.legalWay.prompt'),
};

/** The legal versions the account accepted: evidence, which never changes (D-326). */
function Acceptances({ acceptances }: { acceptances: Acceptance[] }): ReactNode {
  const columns: Column<Acceptance>[] = [
    {
      id: 'document',
      header: tc('console.person.legalDocument'),
      role: 'identifier',
      cell: ({ title, number }) => tc('console.person.legalVersion', { title, number }),
    },
    {
      id: 'way',
      header: tc('console.person.legalWay'),
      role: 'value',
      cell: ({ way }) => ways[way] ?? tc('console.person.legalWay.other'),
    },
    {
      id: 'at',
      header: tc('console.person.legalAt'),
      cell: ({ acceptedAt }) => <Moment at={acceptedAt} />,
    },
  ];
  return (
    <DataRegister
      label={tc('console.person.legal')}
      rows={acceptances}
      rowKey={({ reference, number }) => `${reference}/${String(number)}`}
      rowLabel={({ title, number }) => tc('console.person.legalVersion', { title, number })}
      columns={columns}
      empty={<p>{tc('console.person.legalNone')}</p>}
    />
  );
}

function Workspaces({ workspaces }: { workspaces: PersonWorkspace[] }): ReactNode {
  const { may } = useConsole();
  const columns: Column<PersonWorkspace>[] = [
    {
      id: 'name',
      header: tc('console.person.workspace'),
      role: 'identifier',
      // Organizer 360 is for those who may read workspaces.
      cell: (workspace) =>
        may(TENANTS_PERMISSION) ? (
          <TextLink to={`${consoleBase}/tenants/${workspace.id}`}>{workspace.name}</TextLink>
        ) : (
          workspace.name
        ),
    },
    {
      id: 'membership',
      header: tc('console.person.membership'),
      role: 'status',
      cell: (workspace) => membershipName(workspace.membership),
    },
    {
      id: 'role',
      header: tc('console.person.role'),
      role: 'value',
      cell: roleName,
    },
    {
      id: 'state',
      header: tc('console.person.workspaceState'),
      cell: ({ state }) => <TenantState state={state} />,
    },
    {
      id: 'joined',
      header: tc('console.person.joined'),
      cell: ({ joinedAt }) => <Moment at={joinedAt} />,
    },
  ];
  return (
    <DataRegister
      label={tc('console.person.workspaces')}
      rows={workspaces}
      rowKey={({ id }) => id}
      rowLabel={({ name }) => name}
      columns={columns}
      empty={<p>{tc('console.person.workspacesNone')}</p>}
    />
  );
}
