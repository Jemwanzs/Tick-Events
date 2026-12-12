import type { components, paths } from './schema';

type Problem = components['schemas']['Problem'];
type JsonBody<Path extends keyof paths> = paths[Path] extends {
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

function isProblem(value: unknown): value is Problem {
  return typeof value === 'object' && value !== null && 'code' in value && 'status' in value;
}

export async function apiGet<Path extends keyof paths>(
  path: Path,
  signal?: AbortSignal,
): Promise<JsonBody<Path>> {
  let response: Response;
  try {
    response = await fetch(path, {
      headers: { accept: 'application/json' },
      signal: signal ?? null,
    });
  } catch (error) {
    if (signal?.aborted) throw error;
    throw new ApiError('NETWORK');
  }

  // A proxy in front of the API may answer with something other than JSON.
  const body: unknown = await response.json().catch(() => undefined);
  if (response.ok && body !== undefined) return body as JsonBody<Path>;
  if (isProblem(body)) {
    throw new ApiError(body.code, response.status, body.requestId ?? undefined);
  }
  throw new ApiError('UNEXPECTED_RESPONSE', response.status);
}
