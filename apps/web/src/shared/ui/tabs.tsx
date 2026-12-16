import { useId, useState, type ReactNode } from 'react';
import { Tab, TabList, TabPanel, Tabs as AriaTabs } from 'react-aria-components';

import { useWidthClass } from './use-media';

export interface TabItem {
  id: string;
  label: string;
  content: ReactNode;
}

/**
 * Sections of one record, one at a time. Tabs from 40rem; on phones a select,
 * because a row of tabs would not fit (RESPONSIVE_DESIGN). Use links instead when
 * each section needs its own address.
 */
export function Tabs({ label, items }: { label: string; items: readonly TabItem[] }): ReactNode {
  const [selected, setSelected] = useState(items[0]?.id ?? '');
  const width = useWidthClass();
  const id = useId();

  if (width === 'narrow') {
    return (
      <div className="tabs">
        <div className="field">
          <label className="field-label" htmlFor={id}>
            {label}
          </label>
          <select
            id={id}
            className="select"
            value={selected}
            onChange={(event) => {
              setSelected(event.target.value);
            }}
          >
            {items.map((item) => (
              <option key={item.id} value={item.id}>
                {item.label}
              </option>
            ))}
          </select>
        </div>
        <div>{items.find((item) => item.id === selected)?.content}</div>
      </div>
    );
  }
  return (
    <AriaTabs
      className="tabs"
      selectedKey={selected}
      onSelectionChange={(key) => {
        setSelected(String(key));
      }}
    >
      <TabList className="tab-list" aria-label={label}>
        {items.map((item) => (
          <Tab key={item.id} id={item.id} className="tab">
            {item.label}
          </Tab>
        ))}
      </TabList>
      {items.map((item) => (
        <TabPanel key={item.id} id={item.id} className="tab-panel">
          {item.content}
        </TabPanel>
      ))}
    </AriaTabs>
  );
}
