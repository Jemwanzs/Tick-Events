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
/** What the API answers to such a request, where it answers with something. */
type Answered<Method extends ChangeMethod, Path extends keyof paths> =
  paths[Path] extends Record<
    Method,
    { responses: { 200: { content: { 'application/json': infer Body } } } }
  >
    ? Body
    : paths[Path] extends Record<
          Method,
          { responses: { 201: { content: { 'application/json': infer Body } } } }
        >
      ? Body
      : never;
/** An address, or one with names in braces together with the ids that go there, in order. */
type Address<Path> = Path | readonly [path: Path, ...ids: string[]];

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

function addressOf(address: Address<string>): string {
  if (typeof address === 'string') return address;
  const [path, ...ids] = address;
  return path.replace(/\{\w+\}/g, () => encodeURIComponent(ids.shift() ?? ''));
}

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
  address: Address<Path>,
  isExpected: (body: Partial<ApiBody<Path>>) => boolean,
  signal?: AbortSignal,
  /** What goes after `?`. Parts without a value are left out. */
  query: Record<string, string | undefined> = {},
): Promise<ApiBody<Path>> {
  const given = Object.entries(query).filter((part): part is [string, string] => !!part[1]);
  const path = addressOf(address);
  const search = new URLSearchParams(given).toString();
  const answer = await send(search ? `${path}?${search}` : path, {}, signal);
  return expected(answer, isExpected);
}

function expected<Body>(answer: Answer, isExpected: (body: Partial<Body>) => boolean): Body {
  const { response, body } = answer;
  if (response.ok && isObject(body) && isExpected(body)) return body as Body;
  throw failure(answer);
}

function change(method: ChangeMethod, address: Address<string>, body: unknown): Promise<Answer> {
  return send(addressOf(address), {
    method: method.toUpperCase(),
    ...(body === undefined
      ? {}
      : { headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }),
  });
}

/**
 * Asks for a change. Resolves only when the API says it was accepted (202) or done
 * (204). A request that fails without an answer may still have arrived.
 */
export async function apiSend<Method extends ChangeMethod, Path extends PathWith<Method>>(
  method: Method,
  address: Address<Path>,
  ...[body]: Sent<Method, Path>
): Promise<void> {
  const answer = await change(method, address, body);
  if (![202, 204].includes(answer.response.status)) throw failure(answer);
}

/** Asks for a change that the API answers with something, such as a new secret. */
export async function apiAsk<Method extends ChangeMethod, Path extends PathWith<Method>>(
  method: Method,
  address: Address<Path>,
  isExpected: (body: Partial<Answered<Method, Path>>) => boolean,
  ...[body]: Sent<Method, Path>
): Promise<Answered<Method, Path>> {
  return expected(await change(method, address, body), isExpected);
}

function parse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}
