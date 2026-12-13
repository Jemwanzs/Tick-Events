import { Fragment, useEffect, useId, useRef, useState, type ReactNode } from 'react';
import {
  Button as AriaButton,
  Menu,
  MenuItem,
  MenuTrigger,
  Popover,
  type Selection,
} from 'react-aria-components';

import { t } from '../i18n';
import {
  ArrowDown,
  ArrowUp,
  ArrowUpDown,
  Check,
  ChevronDown,
  ChevronUp,
  Columns3,
} from '../ui/icons';
import { Skeleton } from '../ui/status';
import { useWidthClass } from '../ui/use-media';

export interface Column<T> {
  id: string;
  header: string;
  cell: (row: T) => ReactNode;
  /**
   * identifier names the row: always shown, first, and fixed when the table
   * scrolls. status and value are the other two things a phone card shows.
   */
  role?: 'identifier' | 'status' | 'value';
  /** Also shown at medium width. Identifier, status and value always are. */
  priority?: boolean;
  /** Numbers and amounts line up at the end. */
  align?: 'start' | 'end';
  sortable?: boolean;
}

export interface Sort {
  column: string;
  direction: 'ascending' | 'descending';
}

export interface DataRegisterProps<T> {
  /** Names the register for screen readers, for example "Orders". */
  label: string;
  rows: readonly T[];
  rowKey: (row: T) => string;
  /** The row's name in plain text, for labels such as "Details for …". */
  rowLabel: (row: T) => string;
  columns: readonly Column<T>[];
  /** The one main action on a row, such as a link to open it. */
  action?: (row: T) => ReactNode;
  /** Sorting is done by the caller, usually the API; the register only asks. */
  sort?: Sort;
  onSortChange?: (sort: Sort) => void;
  isLoading?: boolean;
  /** Shown when there are no rows. */
  empty: ReactNode;
}

/**
 * A list of records that changes form with the width (DESIGN_SYSTEM, RSP-8):
 * cards on phones, priority columns with row details on tablets, and a full
 * table with sorting and column choice on desktops. A wide table scrolls
 * sideways only inside its own container, which says so and can be reached by
 * keyboard, and its first column stays in place.
 */
export function DataRegister<T>(props: DataRegisterProps<T>): ReactNode {
  const width = useWidthClass();
  if (props.isLoading) return <Skeleton lines={4} />;
  if (props.rows.length === 0) return props.empty;
  if (width === 'narrow') return <CardList {...props} />;
  return <Table {...props} compact={width === 'medium'} />;
}

function byRole<T>(columns: readonly Column<T>[], role: Column<T>['role']) {
  return columns.find((column) => column.role === role);
}

function CardList<T>({ label, rows, rowKey, columns, action }: DataRegisterProps<T>): ReactNode {
  const identifier = byRole(columns, 'identifier');
  const shown = [byRole(columns, 'status'), byRole(columns, 'value')].filter(
    (column) => column !== undefined,
  );
  return (
    <ul className="register-cards" aria-label={label}>
      {rows.map((row) => (
        <li key={rowKey(row)} className="register-card">
          {identifier && <p className="register-card-title">{identifier.cell(row)}</p>}
          <dl className="register-card-facts">
            {shown.map((column) => (
              <div key={column.id}>
                <dt>{column.header}</dt>
                <dd data-align={column.align}>{column.cell(row)}</dd>
              </div>
            ))}
          </dl>
          {action && <div className="register-card-action">{action(row)}</div>}
        </li>
      ))}
    </ul>
  );
}

function Table<T>({
  label,
  rows,
  rowKey,
  rowLabel,
  columns,
  action,
  sort,
  onSortChange,
  compact,
}: DataRegisterProps<T> & { compact: boolean }): ReactNode {
  const [hidden, setHidden] = useState<ReadonlySet<string>>(new Set());
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const scroller = useRef<HTMLDivElement>(null);
  const [overflows, setOverflows] = useState(false);
  const hintId = useId();

  const important = (column: Column<T>) => Boolean(column.role ?? column.priority);
  const visible = columns.filter((column) =>
    compact ? important(column) : !hidden.has(column.id),
  );
  const tucked = compact ? columns.filter((column) => !important(column)) : [];
  const span = visible.length + (action ? 1 : 0) + (tucked.length > 0 ? 1 : 0);

  // Say so when the table is wider than its box.
  useEffect(() => {
    const element = scroller.current;
    if (!element) return;
    const measure = () => {
      setOverflows(element.scrollWidth > element.clientWidth + 1);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => {
      observer.disconnect();
    };
  }, [visible.length]);

  return (
    <div className="register">
      {!compact && (
        <div className="register-tools">
          <ColumnMenu columns={columns} hidden={hidden} onChange={setHidden} />
        </div>
      )}
      {overflows && (
        <p id={hintId} className="register-hint">
          {t('register.scrollHint')}
        </p>
      )}
      <div
        ref={scroller}
        className="register-scroll"
        role="region"
        aria-label={label}
        aria-describedby={overflows ? hintId : undefined}
        // Reachable by keyboard, so it can be scrolled with arrow keys.
        tabIndex={0}
      >
        <table className="register-table">
          <caption className="visually-hidden">{label}</caption>
          <thead>
            <tr>
              {visible.map((column) => (
                <HeaderCell
                  key={column.id}
                  column={column}
                  sort={sort}
                  onSortChange={compact ? undefined : onSortChange}
                />
              ))}
              {tucked.length > 0 && (
                <th scope="col">
                  <span className="visually-hidden">{t('register.details')}</span>
                </th>
              )}
              {action && (
                <th scope="col">
                  <span className="visually-hidden">{t('register.action')}</span>
                </th>
              )}
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => {
              const key = rowKey(row);
              const isOpen = open.has(key);
              const detailsId = `${hintId}-${key}`;
              return (
                <Fragment key={key}>
                  <tr>
                    {visible.map((column) =>
                      column.role === 'identifier' ? (
                        <th key={column.id} scope="row" data-align={column.align}>
                          {column.cell(row)}
                        </th>
                      ) : (
                        <td key={column.id} data-align={column.align}>
                          {column.cell(row)}
                        </td>
                      ),
                    )}
                    {tucked.length > 0 && (
                      <td className="register-details-cell">
                        <button
                          type="button"
                          className="button icon-button"
                          data-variant="quiet"
                          aria-expanded={isOpen}
                          aria-controls={detailsId}
                          aria-label={t('register.detailsFor', { name: rowLabel(row) })}
                          onClick={() => {
                            const next = new Set(open);
                            if (isOpen) next.delete(key);
                            else next.add(key);
                            setOpen(next);
                          }}
                        >
                          {isOpen ? (
                            <ChevronUp className="button-icon" />
                          ) : (
                            <ChevronDown className="button-icon" />
                          )}
                        </button>
                      </td>
                    )}
                    {action && <td className="register-action-cell">{action(row)}</td>}
                  </tr>
                  {tucked.length > 0 && (
                    <tr id={detailsId} className="register-details" hidden={!isOpen}>
                      <td colSpan={span}>
                        <dl className="register-card-facts">
                          {tucked.map((column) => (
                            <div key={column.id}>
                              <dt>{column.header}</dt>
                              <dd>{column.cell(row)}</dd>
                            </div>
                          ))}
                        </dl>
                      </td>
                    </tr>
                  )}
                </Fragment>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function HeaderCell<T>({
  column,
  sort,
  onSortChange,
}: {
  column: Column<T>;
  sort: Sort | undefined;
  onSortChange: ((sort: Sort) => void) | undefined;
}): ReactNode {
  const active = sort?.column === column.id ? sort.direction : undefined;
  if (!column.sortable || !onSortChange) {
    return (
      <th scope="col" data-align={column.align}>
        {column.header}
      </th>
    );
  }
  const SortIcon =
    active === 'ascending' ? ArrowUp : active === 'descending' ? ArrowDown : ArrowUpDown;
  return (
    <th scope="col" data-align={column.align} aria-sort={active ?? 'none'}>
      <button
        type="button"
        className="register-sort"
        onClick={() => {
          onSortChange({
            column: column.id,
            direction: active === 'ascending' ? 'descending' : 'ascending',
          });
        }}
      >
        {column.header}
        <SortIcon className="register-sort-icon" />
      </button>
    </th>
  );
}

/** Choose which columns a wide table shows. The identifier always stays. */
function ColumnMenu<T>({
  columns,
  hidden,
  onChange,
}: {
  columns: readonly Column<T>[];
  hidden: ReadonlySet<string>;
  onChange: (hidden: ReadonlySet<string>) => void;
}): ReactNode {
  const choosable = columns.filter((column) => column.role !== 'identifier');
  const selected = new Set(
    choosable.filter((column) => !hidden.has(column.id)).map((column) => column.id),
  );
  return (
    <MenuTrigger>
      <AriaButton className="button" data-variant="secondary">
        <Columns3 className="button-icon" />
        {t('register.columns')}
      </AriaButton>
      <Popover className="menu-popover" placement="bottom end" offset={4}>
        <Menu
          className="menu"
          aria-label={t('register.columns')}
          selectionMode="multiple"
          selectedKeys={selected}
          onSelectionChange={(keys: Selection) => {
            if (keys === 'all') {
              onChange(new Set());
              return;
            }
            onChange(
              new Set(
                choosable.filter((column) => !keys.has(column.id)).map((column) => column.id),
              ),
            );
          }}
        >
          {choosable.map((column) => (
            <MenuItem
              key={column.id}
              id={column.id}
              className="menu-item"
              textValue={column.header}
            >
              {({ isSelected }) => (
                <>
                  <span className="menu-check" aria-hidden="true">
                    {isSelected && <Check className="button-icon" />}
                  </span>
                  {column.header}
                </>
              )}
            </MenuItem>
          ))}
        </Menu>
      </Popover>
    </MenuTrigger>
  );
}
