import type { components, paths } from './schema';

type Problem = components['schemas']['Problem'];
export type ApiBody<Path extends keyof paths> = paths[Path] extends {
  get: { responses: { 200: { content: { 'application/json': infer Body } } } };
}
  ? Body
  : never;

/** A failed request. `code` is stable; `requestId` helps support find the log. */
export class ApiError extends Error {
  readonly status: number | undefined;
  readonly code: string;
  readonly requestId: string | undefined;

  constructor(code: string, status?: number, requestId?: string) {
    super(`API request failed: ${code}`);
    this.name = 'ApiError';
    this.code = code;
    this.status = status;
    this.requestId = requestId;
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

/** `isExpected` checks the answer, because a proxy or an older API may differ. */
export async function apiGet<Path extends keyof paths>(
  path: Path,
  isExpected: (body: Partial<ApiBody<Path>>) => boolean,
  signal?: AbortSignal,
): Promise<ApiBody<Path>> {
  const timeLimit = AbortSignal.timeout(TIME_LIMIT_MS);
  let response: Response;
  let body: unknown;
  try {
    response = await fetch(path, {
      headers: { accept: 'application/json' },
      signal: signal ? AbortSignal.any([signal, timeLimit]) : timeLimit,
    });
    // A proxy in front of the API may answer with something other than JSON.
    const text = await response.text();
    body = parse(text);
  } catch (error) {
    if (signal?.aborted) throw error;
    throw new ApiError(timeLimit.aborted ? 'TIMEOUT' : 'NETWORK');
  }

  if (response.ok && isObject(body) && isExpected(body)) {
    return body as ApiBody<Path>;
  }
  if (isProblem(body)) {
    throw new ApiError(body.code, response.status, body.requestId ?? undefined);
  }
  throw new ApiError('UNEXPECTED_RESPONSE', response.status);
}

function parse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}
