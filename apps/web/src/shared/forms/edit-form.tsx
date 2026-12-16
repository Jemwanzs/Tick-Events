import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { useFormContext, type FieldValues, type UseFormReturn } from 'react-hook-form';
import { useBlocker } from 'react-router';

import { t } from '../i18n';
import { Button } from '../ui/button';
import { ConfirmDialog } from '../ui/dialog';
import { InlineAlert } from '../ui/status';
import { Form } from './form';

type Outcome = 'none' | 'saved' | 'failed';

/**
 * A form for changing a saved record (P003 §18 and §19). Save works only when
 * something changed, and says why when it does not. "All changes saved" appears
 * only after onSave resolves; if it rejects, the changes stay and the form says
 * so. Leaving the page with unsaved changes asks first.
 */
export function EditForm<In extends FieldValues, Out extends FieldValues>({
  form,
  onSave,
  children,
}: {
  form: UseFormReturn<In, unknown, Out>;
  /** Resolves once the backend has accepted the change; rejects otherwise. */
  onSave: (values: Out) => Promise<void>;
  children: ReactNode;
}): ReactNode {
  const [outcome, setOutcome] = useState<Outcome>('none');

  async function save(values: Out) {
    const submitted = structuredClone(form.getValues());
    setOutcome('none');
    try {
      await onSave(values);
    } catch {
      setOutcome('failed');
      return;
    }
    // What was sent is the new starting point. Anything typed while it was being
    // sent is still unsaved, so put it back as a change.
    const latest = structuredClone(form.getValues());
    form.reset(submitted);
    for (const name of Object.keys(latest)) {
      if (JSON.stringify(latest[name]) !== JSON.stringify(submitted[name])) {
        form.setValue(name as never, latest[name] as never, { shouldDirty: true });
      }
    }
    setOutcome('saved');
  }

  return (
    <Form form={form} onValid={save}>
      {children}
      <SaveBar
        outcome={outcome}
        onDiscard={() => {
          setOutcome('none');
        }}
      />
    </Form>
  );
}

function SaveBar({ outcome, onDiscard }: { outcome: Outcome; onDiscard: () => void }): ReactNode {
  const {
    reset,
    formState: { isDirty, isSubmitting },
  } = useFormContext();
  const statusId = useId();
  const bar = useRef<HTMLDivElement>(null);

  // Safari does not scroll a focused field clear of the bar by itself.
  useEffect(() => {
    const form = bar.current?.closest('form');
    if (!form) return;
    const uncover = ({ target }: FocusEvent) => {
      requestAnimationFrame(() => {
        if (!bar.current || !(target instanceof HTMLElement) || bar.current.contains(target))
          return;
        if (target.getBoundingClientRect().bottom > bar.current.getBoundingClientRect().top) {
          // Stops short of the bar by the field's scroll margin (app.css).
          target.scrollIntoView({ block: 'nearest' });
        }
      });
    };
    form.addEventListener('focusin', uncover);
    return () => {
      form.removeEventListener('focusin', uncover);
    };
  }, []);

  const clean = outcome === 'saved' ? t('forms.saved') : t('forms.nothingToSave');

  return (
    <>
      {outcome === 'failed' && isDirty && (
        <InlineAlert tone="error" title={t('forms.saveFailed')} announce>
          {t('forms.saveFailedHint')}
        </InlineAlert>
      )}
      <div ref={bar} className="save-bar">
        <Button
          type="submit"
          isPending={isSubmitting}
          pendingLabel={t('forms.saving')}
          {...(isDirty ? {} : { reasonId: statusId })}
        >
          {t('forms.save')}
        </Button>
        {isDirty && !isSubmitting && (
          <Button
            variant="quiet"
            onClick={() => {
              reset();
              onDiscard();
              // This button is about to go; keep the person's place in the form.
              bar.current?.querySelector('button')?.focus();
            }}
          >
            {t('forms.discard')}
          </Button>
        )}
        <p id={statusId} role="status" className="save-bar-status">
          {isDirty ? t('forms.unsaved') : clean}
        </p>
      </div>
      <UnsavedGuard when={isDirty} />
    </>
  );
}

/**
 * Asks before unsaved changes are lost: a dialog for links inside the app, the
 * browser's own question when the tab closes or reloads.
 */
function UnsavedGuard({ when }: { when: boolean }): ReactNode {
  const blocker = useBlocker(
    ({ currentLocation, nextLocation }) =>
      when && currentLocation.pathname !== nextLocation.pathname,
  );
  const leaving = useRef(false);

  useEffect(() => {
    if (!when) return;
    const warn = (event: BeforeUnloadEvent) => {
      event.preventDefault();
    };
    window.addEventListener('beforeunload', warn);
    return () => {
      window.removeEventListener('beforeunload', warn);
    };
  }, [when]);

  return (
    <ConfirmDialog
      title={t('forms.leaveTitle')}
      confirmLabel={t('forms.leave')}
      isOpen={blocker.state === 'blocked'}
      onOpenChange={(isOpen) => {
        // Also called after Leave, when there is nothing left to cancel.
        if (!isOpen && !leaving.current) blocker.reset?.();
      }}
      onConfirm={() => {
        leaving.current = true;
        blocker.proceed?.();
      }}
    >
      <p>{t('forms.leaveBody')}</p>
    </ConfirmDialog>
  );
}
