import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { apiSend } from '../../shared/api/client';
import { currentLocale } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { Dialog } from '../../shared/ui/dialog';
import { ExternalTextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { showToast } from '../../shared/ui/toast';
import {
  accountTermsQuery,
  isOutOfDate,
  legalDocumentPath,
  legalVersionPath,
  type PublishedVersion,
} from './legal';

/** A date in the reader's own time zone; no account is needed to read a document. */
export function legalDate(instant: string): string {
  return new Intl.DateTimeFormat(currentLocale(), { dateStyle: 'long' }).format(new Date(instant));
}

/**
 * Links to each version to accept, opening in a new tab so that a half-filled form is
 * not lost, with what changed in each.
 */
export function TermsLinks({
  versions,
  exact = false,
}: {
  versions: readonly PublishedVersion[];
  /** Link to the exact version rather than the document, as when it is being accepted. */
  exact?: boolean;
}): ReactNode {
  return (
    <ul className="stack">
      {versions.map((version) => (
        <li key={version.versionId}>
          <ExternalTextLink
            href={
              exact
                ? legalVersionPath(version.reference, version.number)
                : legalDocumentPath(version.reference)
            }
            newTab
          >
            {ta('account.legal.linkName', { title: version.title, number: version.number })}
          </ExternalTextLink>
          {version.number > 1 && (
            <p className="muted">
              {ta('account.legal.whatChanged', { summary: version.changeSummary })}
            </p>
          )}
        </li>
      ))}
    </ul>
  );
}

/**
 * Asks a signed-in person to accept the versions in force they have not accepted yet.
 * It does not stop them working: "Not now" hides it until the page is loaded again,
 * and the API records only what they accept (D-326).
 */
export function PendingTerms(): ReactNode {
  const { data } = useQuery(accountTermsQuery);
  const [later, setLater] = useState(false);
  const client = useQueryClient();
  const accept = useMutation({
    mutationFn: (versions: string[]) =>
      apiSend('post', '/api/v1/account/legal/acceptances', { versions }),
    onSuccess: async () => {
      showToast(ta('account.legal.accepted'), 'success');
      await client.invalidateQueries({ queryKey: accountTermsQuery.queryKey });
    },
    onError: async (error) => {
      // A newer version came into force meanwhile: show it instead.
      if (isOutOfDate(error, 'versions')) {
        await client.invalidateQueries({ queryKey: accountTermsQuery.queryKey });
      }
    },
  });
  const pending = data?.pending ?? [];
  if (pending.length === 0) return null;
  return (
    <Dialog
      title={ta('account.legal.promptTitle')}
      isOpen={!later}
      onOpenChange={(open) => {
        if (!open) setLater(true);
      }}
    >
      {(close) => (
        <div className="stack">
          <p>{ta('account.legal.promptLead')}</p>
          <TermsLinks versions={pending} exact />
          {accept.error && (
            <InlineAlert
              tone="error"
              announce
              title={
                isOutOfDate(accept.error, 'versions')
                  ? ta('account.legal.outOfDate')
                  : ta('account.legal.notSaved')
              }
            />
          )}
          <div className="cluster">
            <Button
              isPending={accept.isPending}
              pendingLabel={ta('account.legal.accepting')}
              onClick={() => {
                accept.mutate(pending.map((version) => version.versionId));
              }}
            >
              {ta('account.legal.promptAccept')}
            </Button>
            <Button variant="secondary" onClick={close}>
              {ta('account.legal.promptLater')}
            </Button>
          </div>
        </div>
      )}
    </Dialog>
  );
}
