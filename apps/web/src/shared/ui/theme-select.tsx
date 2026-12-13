import { useState, type ReactNode } from 'react';

import { t } from '../i18n';
import { applyTheme, currentTheme, isTheme, themes } from './theme';

export function ThemeSelect(): ReactNode {
  const [theme, setTheme] = useState(currentTheme);
  return (
    <select
      className="select"
      aria-label={t('theme.label')}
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
          {t(`theme.${option}`)}
        </option>
      ))}
    </select>
  );
}
