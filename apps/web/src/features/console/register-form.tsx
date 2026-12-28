import type { ReactNode } from 'react';

import { knownText, tc } from '../../shared/i18n/console';

/** Why the API refused a change to a register, in words. */
export function registerProblem(code: string): string {
  return knownText(`console.registers.problems.${code}`) ?? tc('console.change.problems.NOT_VALID');
}

/** The reason every change to a register needs (D-294). Kept in its history. */
export function ReasonInput({
  id,
  value,
  onChange,
}: {
  id: string;
  value: string;
  onChange: (value: string) => void;
}): ReactNode {
  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {tc('console.change.reason')}
      </label>
      <p className="field-description" id={`${id}-hint`}>
        {tc('console.markets.reasonHint')}
      </p>
      <input
        id={id}
        className="input"
        autoComplete="off"
        maxLength={1000}
        aria-describedby={`${id}-hint`}
        value={value}
        onChange={(event) => {
          onChange(event.target.value);
        }}
      />
    </div>
  );
}
