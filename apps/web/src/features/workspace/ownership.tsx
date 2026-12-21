import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import * as v from 'valibot';

import { apiAsk, apiSend } from '../../shared/api/client';
import { RadioGroupField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useIdentityCheck } from '../account/security/identity-check';
import { useMoments } from '../account/security/moment';
import { ownershipQuery, placeKey, workspacesKey, type Offer } from './queries';
import { Refusal } from './refusal';
import { useQuestion } from './use-question';
import { useWorkspace } from './use-workspace';

/**
 * The open offer of ownership, for the two sides of it: the member it was made to may
 * accept or decline it; an owner may withdraw it. Nothing when there is none.
 */
export function OwnershipOffer({ to }: { to?: string }): ReactNode {
  const { place } = useWorkspace();
  const { data } = useQuery(ownershipQuery(place));
  const offer = data?.offer;
  if (!offer || (to !== undefined && offer.toMembershipId !== to)) return null;
  return <OfferCard offer={offer} />;
}

function OfferCard({ offer }: { offer: Offer }): ReactNode {
  const { place, workspace } = useWorkspace();
  const client = useQueryClient();
  const moments = useMoments();
  const { ask, isBusy, problem, dialogs } = useQuestion(place);
  const isMine = offer.toMembershipId === workspace.membershipId;
  const values = { from: offer.fromName, to: offer.toName, until: moments(offer.expiresAt) };
  const path = [
    '/api/v1/workspaces/{workspaceId}/ownership/{offerId}',
    workspace.id,
    offer.id,
  ] as const;
  const withdraw = () => apiSend('delete', path);
  return (
    <section className="card stack" aria-labelledby="offer-title">
      <h2 id="offer-title">{tw('workspace.ownership.title')}</h2>
      <p className="measure">
        {isMine
          ? tw(offer.stays ? 'workspace.ownership.toYouStays' : 'workspace.ownership.toYou', values)
          : tw(offer.stays ? 'workspace.ownership.sentStays' : 'workspace.ownership.sent', values)}
      </p>
      {problem}
      <div className="cluster">
        {isMine && (
          <Button
            isPending={isBusy}
            onClick={() => {
              ask({
                title: tw('workspace.ownership.accept.title'),
                text: tw('workspace.ownership.accept.lead'),
                confirmLabel: tw('workspace.ownership.accept'),
                request: () =>
                  apiSend('post', [
                    '/api/v1/workspaces/{workspaceId}/ownership/{offerId}/accept',
                    workspace.id,
                    offer.id,
                  ]),
                done: tw('workspace.ownership.accept.done'),
                afterwards: async () => {
                  // Their rights, and the roles their list shows, have changed.
                  await client.invalidateQueries({ queryKey: workspacesKey(place.person) });
                  await client.invalidateQueries({ queryKey: placeKey(place) });
                },
              });
            }}
          >
            {tw('workspace.ownership.accept')}
          </Button>
        )}
        <Button
          variant="secondary"
          isPending={isBusy}
          onClick={() => {
            const id = isMine ? 'decline' : 'withdraw';
            ask({
              title: tw(`workspace.ownership.${id}.title`),
              text: tw(`workspace.ownership.${id}.lead`, values),
              confirmLabel: tw(`workspace.ownership.${id}`),
              isDanger: !isMine,
              request: withdraw,
              done: tw(`workspace.ownership.${id}.done`),
            });
          }}
        >
          {tw(isMine ? 'workspace.ownership.decline' : 'workspace.ownership.withdraw')}
        </Button>
      </div>
      {dialogs}
    </section>
  );
}

/**
 * An owner offers ownership to a member, who becomes an owner by accepting. The one who
 * offers stays an owner, or becomes an administrator (D-169).
 */
export function OfferOwnership({ to, name }: { to: string; name: string }): ReactNode {
  const { place, workspace } = useWorkspace();
  const client = useQueryClient();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(v.object({ stay: v.picklist(['yes', 'no']) }), { stay: 'yes' });
  return (
    <section className="stack" aria-labelledby="hand-over-title">
      <h2 id="hand-over-title">{tw('workspace.ownership.offer')}</h2>
      <p className="measure">{tw('workspace.ownership.offer.lead', { name })}</p>
      <div className="measure">
        <Form
          form={form}
          onValid={({ stay }) =>
            attempt(async () => {
              await confirmed(() =>
                apiAsk(
                  'post',
                  ['/api/v1/workspaces/{workspaceId}/ownership', workspace.id],
                  (body) => typeof body.id === 'string',
                  { membershipId: to, stay: stay === 'yes' },
                ),
              );
              await client.invalidateQueries({ queryKey: [...placeKey(place), 'ownership'] });
              showToast(tw('workspace.ownership.offer.done', { name }), 'success');
            })
          }
        >
          <RadioGroupField
            name="stay"
            label={tw('workspace.ownership.afterwards')}
            options={[
              { value: 'yes', label: tw('workspace.ownership.stay') },
              { value: 'no', label: tw('workspace.ownership.step') },
            ]}
          />
          {error !== undefined && <Refusal error={error} />}
          <Button type="submit" variant="secondary" isPending={form.formState.isSubmitting}>
            {tw('workspace.ownership.offer')}
          </Button>
        </Form>
      </div>
      {dialog}
    </section>
  );
}
