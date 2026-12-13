import { useState, type ReactNode } from 'react';

import { messages } from '../messages';
import { applyTheme, currentTheme, isTheme, themes } from './theme';

export function ThemeSelect(): ReactNode {
  const [theme, setTheme] = useState(currentTheme);
  return (
    <select
      className="select"
      aria-label={messages.theme.label}
      value={theme}
      onChange={(event) => {
        const { value } = event.target;
        if (!isTheme(value)) return;
        applyTheme(value);
        setTheme(value);
      }}
    >
      {themes.map((option) => (
        <option key={option} value={option}>
          {messages.theme[option]}
        </option>
      ))}
    </select>
  );
}
