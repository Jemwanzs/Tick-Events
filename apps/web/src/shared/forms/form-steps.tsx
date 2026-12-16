import { useContext, useEffect, useRef, useState, type ReactNode } from 'react';
import { useFormContext } from 'react-hook-form';

import { t } from '../i18n';
import { Button } from '../ui/button';
import { RevealFieldContext, useFieldIds } from './form';

export interface FormStep {
  id: string;
  title: string;
  /** Top-level names of the fields on this step, checked before moving on. */
  fields: readonly string[];
  content: ReactNode;
}

/**
 * A long form in steps, inside a Form. Continue checks only this step, and moves
 * to the first field with a problem if there is one. Back never checks and never
 * loses an answer. Focus moves to each new step's heading, so the change is heard.
 */
export function FormSteps({
  steps,
  submitLabel,
}: {
  steps: readonly FormStep[];
  submitLabel: string;
}): ReactNode {
  const {
    trigger,
    getFieldState,
    formState: { isSubmitting },
  } = useFormContext();
  const fieldId = useFieldIds();
  const revealRef = useContext(RevealFieldContext);
  const [index, setIndex] = useState(0);
  const heading = useRef<HTMLHeadingElement>(null);
  const fieldToFocus = useRef<string>(undefined);
  const shown = useRef(index);
  const step = steps[index];

  // The error summary can name a field on another step: go there, then focus it.
  useEffect(() => {
    revealRef.current = (name) => {
      const target = steps.findIndex((entry) => entry.fields.includes(name));
      if (target < 0) return;
      fieldToFocus.current = fieldId(name);
      setIndex(target);
    };
    return () => {
      revealRef.current = undefined;
    };
  }, [revealRef, steps, fieldId]);

  useEffect(() => {
    if (shown.current === index) return;
    shown.current = index;
    const field = fieldToFocus.current ? document.getElementById(fieldToFocus.current) : null;
    fieldToFocus.current = undefined;
    (field ?? heading.current)?.focus();
  }, [index]);

  if (!step) return null;
  const { fields } = step;

  async function next() {
    if (await trigger([...fields])) {
      setIndex(index + 1);
      return;
    }
    const wrong = fields.find((name) => getFieldState(name).invalid);
    if (wrong) document.getElementById(fieldId(wrong))?.focus();
  }

  return (
    <div className="form-steps">
      <div>
        <p className="form-steps-count">
          {t('forms.stepOf', { step: index + 1, total: steps.length })}
        </p>
        <h3 ref={heading} tabIndex={-1}>
          {step.title}
        </h3>
      </div>
      {step.content}
      <div className="form-steps-actions">
        {index === steps.length - 1 ? (
          <Button key="submit" type="submit" isPending={isSubmitting}>
            {submitLabel}
          </Button>
        ) : (
          // A submit button, so that Enter in a field continues too.
          <Button
            key="next"
            type="submit"
            onClick={(event) => {
              event.preventDefault();
              void next();
            }}
          >
            {t('forms.continue')}
          </Button>
        )}
        {index > 0 && (
          <Button
            variant="secondary"
            onClick={() => {
              setIndex(index - 1);
            }}
          >
            {t('forms.back')}
          </Button>
        )}
      </div>
    </div>
  );
}
