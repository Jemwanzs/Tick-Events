import js from '@eslint/js';
import prettier from 'eslint-config-prettier';
import reactHooks from 'eslint-plugin-react-hooks';
import { defineConfig, globalIgnores } from 'eslint/config';
import globals from 'globals';
import tseslint from 'typescript-eslint';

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
    files: ['apps/web/src/shared/ui/icons.ts'],
    rules: { 'no-restricted-imports': 'off' },
  },
  prettier,
);
