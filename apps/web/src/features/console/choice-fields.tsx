import { parseDate, toZoned } from '@internationalized/date';
import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { tc } from '../../shared/i18n/console';
import { tenantsQuery } from './queries';
import { useConsole } from './use-console';

/** The first moment of a day in a time zone, as the API takes instants. */
export function dayStart(date: string, timeZone: string): string | undefined {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return undefined;
  try {
    return toZoned(parseDate(date), timeZone).toDate().toISOString();
  } catch {
    return undefined;
  }
}

/** One choice among a few, in the markup of the shared choice fields. */
export function Choices<Value extends string>({
  name,
  label,
  options,
  value,
  onChange,
}: {
  name: string;
  label: string;
  options: readonly { value: Value; label: string }[];
  value: Value;
  onChange: (value: Value) => void;
}): ReactNode {
  return (
    <fieldset className="field fieldset">
      <legend className="field-label">{label}</legend>
      <div className="choice-list">
        {options.map((option) => (
          <div key={option.value} className="check-field">
            <input
              id={`${name}-${option.value}`}
              type="radio"
              className="radio"
              name={name}
              value={option.value}
              checked={value === option.value}
              onChange={() => {
                onChange(option.value);
              }}
            />
            <label htmlFor={`${name}-${option.value}`}>{option.label}</label>
          </div>
        ))}
      </div>
    </fieldset>
  );
}

/**
 * Finds a workspace by name and chooses it. Closed workspaces are left out, since
 * nothing new is given to one. Answers the id chosen, or nothing while none is.
 */
export function WorkspacePicker({
  id,
  value,
  onChange,
}: {
  id: string;
  value: string;
  onChange: (id: string) => void;
}): ReactNode {
  const { person } = useConsole();
  const [search, setSearch] = useState('');
  const { data: tenants } = useQuery(
    tenantsQuery(person, { search: search.trim(), state: '', sort: 'name', page: 1 }),
  );
  const choices = (tenants?.items ?? []).filter(({ state }) => state !== 'closed');
  const chosen = choices.some((one) => one.id === value) ? value : '';
  return (
    <>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-search`}>
          {tc('console.workspacePicker.search')}
        </label>
        <input
          id={`${id}-search`}
          className="input"
          type="search"
          autoComplete="off"
          value={search}
          onChange={(event) => {
            setSearch(event.target.value);
            // Another search starts the choice again, so nothing hidden stays chosen.
            if (value) onChange('');
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor={id}>
          {tc('console.workspacePicker.which')}
        </label>
        {tenants && choices.length === 0 ? (
          <p id={id}>{tc('console.workspacePicker.none')}</p>
        ) : (
          <select
            id={id}
            className="select"
            value={chosen}
            onChange={(event) => {
              onChange(event.target.value);
            }}
          >
            <option value="">{tc('console.workspacePicker.choose')}</option>
            {choices.map((one) => (
              <option key={one.id} value={one.id}>
                {one.name}
              </option>
            ))}
          </select>
        )}
      </div>
    </>
  );
}
