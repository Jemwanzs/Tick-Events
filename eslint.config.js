import js from '@eslint/js';
import prettier from 'eslint-config-prettier';
import reactHooks from 'eslint-plugin-react-hooks';
import { defineConfig, globalIgnores } from 'eslint/config';
import globals from 'globals';
import tseslint from 'typescript-eslint';

/** Props that people read or hear. */
const TEXT_PROPS =
  '/^(aria-label|aria-description|aria-valuetext|aria-roledescription|title|alt|placeholder|label|description|hint|message|errorMessage|disabledReason|pendingLabel|heading|body)$/';

export default defineConfig(
  globalIgnores([
    '**/dist/',
    'backend/',
    '.local/',
    '**/playwright-report/',
    '**/test-results/',
    'apps/web/src/shared/api/schema.ts',
  ]),
  js.configs.recommended,
  {
    files: ['**/*.{js,mjs}'],
    ignores: ['apps/web/public/**'],
    languageOptions: { globals: globals.node },
  },
  {
    files: ['apps/web/public/**/*.js'],
    languageOptions: { globals: globals.browser },
  },
  {
    files: ['**/*.{ts,tsx}'],
    extends: [tseslint.configs.strictTypeChecked, tseslint.configs.stylisticTypeChecked],
    languageOptions: { parserOptions: { projectService: true } },
  },
  {
    files: ['apps/web/src/**/*.{ts,tsx}'],
    extends: [reactHooks.configs.flat.recommended],
    languageOptions: { globals: globals.browser },
    rules: {
      // One small, consistent icon set: see shared/ui/icons.ts.
      'no-restricted-imports': [
        'error',
        { paths: [{ name: 'lucide-react', message: 'Import icons from shared/ui/icons.' }] },
      ],
    },
  },
  {
    // Interface text comes from the catalogues (shared/i18n), never from components.
    files: ['apps/web/src/**/*.tsx'],
    ignores: ['**/*.test.tsx'],
    rules: {
      'no-restricted-syntax': [
        'error',
        {
          selector: 'JSXText[value=/[A-Za-z]/]',
          message: 'Put interface text in shared/i18n/en.json and show it with t().',
        },
        {
          selector: `JSXAttribute[name.name=${TEXT_PROPS}] > Literal[value=/[A-Za-z]/]`,
          message: 'Put interface text in shared/i18n/en.json and show it with t().',
        },
        {
          selector: `JSXAttribute[name.name=${TEXT_PROPS}] > JSXExpressionContainer > :matches(Literal[value=/[A-Za-z]/], TemplateLiteral)`,
          message: 'Put interface text in shared/i18n/en.json and show it with t().',
        },
      ],
    },
  },
  {
    files: ['apps/web/src/shared/ui/icons.ts'],
    rules: { 'no-restricted-imports': 'off' },
  },
  prettier,
);
