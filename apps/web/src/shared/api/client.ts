import type { components, paths } from './schema';

type Problem = components['schemas']['Problem'];
export type FieldProblem = components['schemas']['FieldProblem'];
export type ApiBody<Path extends keyof paths> = paths[Path] extends {
  get: { responses: { 200: { content: { 'application/json': infer Body } } } };
}
  ? Body
  : never;

type ChangeMethod = 'post' | 'put' | 'delete';
/** Addresses that take this kind of change. */
type PathWith<Method extends ChangeMethod> = {
  [Path in keyof paths]: paths[Path] extends Record<Method, object> ? Path : never;
}[keyof paths];
/** What such a request sends: one argument, or none. */
type Sent<Method extends ChangeMethod, Path extends keyof paths> =
  paths[Path] extends Record<
    Method,
    { requestBody: { content: { 'application/json': infer Body } } }
  >
    ? [body: Body]
    : [];

interface Details {
  status?: number | undefined;
  requestId?: string | undefined;
  fields?: readonly FieldProblem[];
  retryAfter?: number | undefined;
}

/** A failed request. `code` is stable; `requestId` helps support find the log. */
export class ApiError extends Error {
  readonly status: number | undefined;
  readonly code: string;
  readonly requestId: string | undefined;
  /** What to correct, for `NOT_VALID`. */
  readonly fields: readonly FieldProblem[];
  /** Seconds to wait, for `TOO_MANY_ATTEMPTS`. */
  readonly retryAfter: number | undefined;

  constructor(code: string, { status, requestId, fields = [], retryAfter }: Details = {}) {
    super(`API request failed: ${code}`);
    this.name = 'ApiError';
    this.code = code;
    this.status = status;
    this.requestId = requestId;
    this.fields = fields;
    this.retryAfter = retryAfter;
  }
}

function isObject(value: unknown): value is object {
  return typeof value === 'object' && value !== null;
}

function isProblem(value: unknown): value is Problem {
  return isObject(value) && 'code' in value && 'status' in value;
}

/** Longer than the API's own limits, so that its clearer answer arrives first. */
const TIME_LIMIT_MS = 20_000;

interface Answer {
  response: Response;
  body: unknown;
}

async function send(
  path: string,
  options: { method?: string; headers?: Record<string, string>; body?: string },
  signal?: AbortSignal,
): Promise<Answer> {
  const timeLimit = AbortSignal.timeout(TIME_LIMIT_MS);
  try {
    const response = await fetch(path, {
      ...options,
      headers: { accept: 'application/json', ...options.headers },
      signal: signal ? AbortSignal.any([signal, timeLimit]) : timeLimit,
    });
    // A proxy in front of the API may answer with something other than JSON.
    return { response, body: parse(await response.text()) };
  } catch (error) {
    if (signal?.aborted) throw error;
    throw new ApiError(timeLimit.aborted ? 'TIMEOUT' : 'NETWORK');
  }
}

function failure({ response, body }: Answer): ApiError {
  const { status } = response;
  if (!isProblem(body)) return new ApiError('UNEXPECTED_RESPONSE', { status });
  const wait = Number(response.headers.get('retry-after'));
  return new ApiError(body.code, {
    status,
    requestId: body.requestId ?? undefined,
    fields: body.errors ?? [],
    retryAfter: wait > 0 ? wait : undefined,
  });
}

/** `isExpected` checks the answer, because a proxy or an older API may differ. */
export async function apiGet<Path extends keyof paths>(
  path: Path,
  isExpected: (body: Partial<ApiBody<Path>>) => boolean,
  signal?: AbortSignal,
): Promise<ApiBody<Path>> {
  const answer = await send(path, {}, signal);
  const { response, body } = answer;
  if (response.ok && isObject(body) && isExpected(body)) {
    return body as ApiBody<Path>;
  }
  throw failure(answer);
}

/**
 * Asks for a change. Resolves only when the API says it was accepted (202) or done
 * (204). A request that fails without an answer may still have arrived.
 */
export async function apiSend<Method extends ChangeMethod, Path extends PathWith<Method>>(
  method: Method,
  path: Path,
  ...[body]: Sent<Method, Path>
): Promise<void> {
  const answer = await send(path, {
    method: method.toUpperCase(),
    ...(body === undefined
      ? {}
      : { headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }),
  });
  if (![202, 204].includes(answer.response.status)) throw failure(answer);
}

function parse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}
