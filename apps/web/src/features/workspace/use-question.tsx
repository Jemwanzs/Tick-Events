import { useQueryClient } from '@tanstack/react-query';
import { useId, useState, type ReactNode } from 'react';

import { ApiError } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { tw } from '../../shared/i18n/workspace';
import { ConfirmDialog } from '../../shared/ui/dialog';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useIdentityCheck } from '../account/security/identity-check';
import { placeKey, type Place } from './queries';
import { Refusal } from './refusal';

/** The API's own limit. */
const LONGEST_REASON = 1000;

/** A change that asks first. */
export interface Question {
  title: string;
  text: string;
  confirmLabel: string;
  isDanger?: boolean;
  /** Offers to write down why. */
  asksReason?: boolean;
  request: (reason: string | null) => Promise<void>;
  done: string;
  /** In place of reading the workspace again. */
  afterwards?: () => Promise<void>;
}

/**
 * Asks before a change inside a workspace, makes it, and says so once the API has. Put
 * `dialogs` and `problem` on the page. One change runs at a time.
 */
export function useQuestion(place: Place): {
  ask: (question: Question) => void;
  isBusy: boolean;
  problem: ReactNode;
  dialogs: ReactNode;
} {
  const client = useQueryClient();
  const { confirmed, dialog: identity } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const [question, setQuestion] = useState<Question>();
  const [isAsking, setAsking] = useState(false);
  const [isBusy, setBusy] = useState(false);
  const [reason, setReason] = useState('');
  const reasonId = useId();

  const refresh = () => client.invalidateQueries({ queryKey: placeKey(place) });
  const carryOut = async ({ request, done, afterwards }: Question) => {
    setBusy(true);
    await attempt(async () => {
      try {
        await confirmed(() => request(reason.trim() === '' ? null : reason.trim()));
      } catch (refused) {
        // What this page shows may be out of date, and that may be why.
        if (refused instanceof ApiError) void refresh();
        throw refused;
      }
      await (afterwards ?? refresh)();
      showToast(done, 'success');
      // The button that was pressed may be gone.
      document.getElementById('main')?.focus();
    });
    setBusy(false);
  };

  return {
    isBusy,
    ask: (next) => {
      if (isBusy) return;
      setReason('');
      setQuestion(next);
      setAsking(true);
    },
    problem: error !== undefined && <Refusal error={error} />,
    dialogs: (
      <>
        <ConfirmDialog
          title={question?.title ?? ''}
          confirmLabel={question?.confirmLabel ?? ''}
          confirmVariant={question?.isDanger ? 'danger' : 'primary'}
          isOpen={isAsking}
          onOpenChange={setAsking}
          onConfirm={() => {
            if (question) void carryOut(question);
          }}
        >
          <div className="stack">
            <p>{question?.text}</p>
            {question?.asksReason && (
              <div className="field">
                <label className="field-label" htmlFor={reasonId}>
                  {tw('workspace.member.reason')}{' '}
                  <span className="field-optional">{t('forms.optional')}</span>
                </label>
                <p className="field-description" id={`${reasonId}-hint`}>
                  {tw('workspace.member.reasonHint')}
                </p>
                <input
                  id={reasonId}
                  className="input"
                  aria-describedby={`${reasonId}-hint`}
                  maxLength={LONGEST_REASON}
                  autoComplete="off"
                  value={reason}
                  onChange={(event) => {
                    setReason(event.target.value);
                  }}
                />
              </div>
            )}
          </div>
        </ConfirmDialog>
        {identity}
      </>
    ),
  };
}
