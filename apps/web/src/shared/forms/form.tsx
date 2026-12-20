import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useId,
  useRef,
  type ReactNode,
  type RefObject,
} from 'react';
import {
  FormProvider,
  useForm,
  useFormContext,
  type DefaultValues,
  type FieldErrors,
  type FieldValues,
  type Resolver,
  type UseFormReturn,
} from 'react-hook-form';
import * as v from 'valibot';

import { t } from '../i18n';

/**
 * Forms: React Hook Form keeps the values, Valibot checks them (D-021). Checking
 * here helps the person; the backend checks again and decides.
 */

type Schema = v.GenericSchema<FieldValues, FieldValues>;

/**
 * Turns Valibot issues into one message per field, keyed by the top-level name.
 * Composite fields, such as a phone number with its country, report as one field.
 */
export function valibotResolver<S extends Schema>(
  schema: S,
): Resolver<v.InferInput<S>, unknown, v.InferOutput<S>> {
  return (values) => {
    const result = v.safeParse(schema, values, { abortPipeEarly: true });
    if (result.success) return { values: result.output, errors: {} };
    const errors: Record<string, { type: string; message: string }> = {};
    for (const issue of result.issues) {
      const key = issue.path?.[0]?.key;
      const name = typeof key === 'string' ? key : 'root';
      errors[name] ??= { type: issue.type, message: issue.message };
    }
    return { values: {}, errors: errors as FieldErrors<v.InferInput<S>> };
  };
}

/**
 * schema may be a function of the current values, for rules that depend on
 * another field, such as decimal places that depend on the chosen currency.
 */
export function useSchemaForm<S extends Schema>(
  schema: S | ((values: v.InferInput<S>) => S),
  defaultValues: DefaultValues<v.InferInput<S>>,
): UseFormReturn<v.InferInput<S>, unknown, v.InferOutput<S>> {
  return useForm<v.InferInput<S>, unknown, v.InferOutput<S>>({
    resolver: (values, context, options) =>
      valibotResolver(typeof schema === 'function' ? schema(values) : schema)(
        values,
        context,
        options,
      ),
    defaultValues,
    // Check a field when it is left, then on each change once it has an error.
    mode: 'onTouched',
    // The error summary takes focus instead, so the whole list is announced.
    shouldFocusError: false,
    reValidateMode: 'onChange',
  });
}

const FormIdContext = createContext('form');

/** Shows a field that is not on the page now, such as one on another step, and focuses it. */
export const RevealFieldContext = createContext<RefObject<((name: string) => void) | undefined>>({
  current: undefined,
});

/** The id of a field's first control, so the error summary can link to it. */
export function useFieldId(name: string): string {
  return useFieldIds()(name);
}

/** As useFieldId, for several fields at once. */
export function useFieldIds(): (name: string) => string {
  const prefix = useContext(FormIdContext);
  return useCallback((name) => `${prefix}-${name}`, [prefix]);
}

/**
 * A form with an error summary. After a failed submit, focus moves to the
 * summary, so screen readers announce it; each entry links to its field.
 */
export function Form<In extends FieldValues, Out extends FieldValues>({
  form,
  onValid,
  children,
}: {
  form: UseFormReturn<In, unknown, Out>;
  onValid: (values: Out) => void | Promise<void>;
  children: ReactNode;
}): ReactNode {
  const id = useId();
  const reveal = useRef<(name: string) => void>(undefined);
  return (
    <FormProvider {...form}>
      <RevealFieldContext value={reveal}>
        <FormIdContext value={id}>
          <form
            className="form"
            noValidate
            onSubmit={(event) => {
              // Only the values: the library would hand over the event as well.
              void form.handleSubmit((values) => onValid(values))(event);
            }}
          >
            <ErrorSummary />
            {children}
          </form>
        </FormIdContext>
      </RevealFieldContext>
    </FormProvider>
  );
}

function ErrorSummary(): ReactNode {
  const {
    formState: { errors, submitCount, isSubmitSuccessful },
  } = useFormContext();
  const prefix = useContext(FormIdContext);
  const reveal = useContext(RevealFieldContext);
  const summary = useRef<HTMLDivElement>(null);
  const entries = Object.entries(errors).flatMap(([name, error]) =>
    typeof error?.message === 'string' ? [[name, error.message] as const] : [],
  );
  const shown = submitCount > 0 && !isSubmitSuccessful && entries.length > 0;

  // Only after a submit, not while typing.
  useEffect(() => {
    if (submitCount > 0) summary.current?.focus();
  }, [submitCount]);

  if (!shown) return null;
  return (
    <div
      ref={summary}
      className="error-summary"
      tabIndex={-1}
      aria-labelledby={`${prefix}-summary-title`}
      role="group"
    >
      <h2 id={`${prefix}-summary-title`}>{t('forms.summaryTitle')}</h2>
      <ul>
        {entries.map(([name, message]) => (
          <li key={name}>
            <a
              href={`#${prefix}-${name}`}
              onClick={(event) => {
                event.preventDefault();
                const field = document.getElementById(`${prefix}-${name}`);
                if (field) field.focus();
                else reveal.current?.(name);
              }}
            >
              {message}
            </a>
          </li>
        ))}
      </ul>
    </div>
  );
}
