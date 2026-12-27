/**
 * The browser's half of a passkey ceremony (D-289, D-197). The API sends options for
 * `navigator.credentials` with binary values in base64url, and takes the device's answer
 * back in the same form, as `PublicKeyCredential.toJSON()` writes it. Browsers that
 * cannot write that themselves get the same thing from here.
 */

type Json = Record<string, unknown>;

/**
 * Whether this browser can use passkeys at all. Some browsers have
 * `PublicKeyCredential` without `navigator.credentials`, so neither is assumed.
 */
export function canUsePasskeys(): boolean {
  if (typeof window === 'undefined' || typeof window.PublicKeyCredential !== 'function') {
    return false;
  }
  const { credentials } = navigator as Partial<Navigator>;
  return typeof credentials?.get === 'function' && typeof credentials.create === 'function';
}

/** What went wrong at the device, in a way pages can explain. */
export class PasskeyNotUsed extends Error {
  /** `exists`: this device already has a passkey for the account. */
  readonly reason: 'dismissed' | 'exists';

  constructor(reason: 'dismissed' | 'exists') {
    super(reason);
    this.reason = reason;
  }
}

export function fromBase64url(text: string): ArrayBuffer {
  const padded = text.replace(/-/g, '+').replace(/_/g, '/');
  const binary = atob(padded + '='.repeat((4 - (padded.length % 4)) % 4));
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return bytes.buffer;
}

export function toBase64url(buffer: ArrayBuffer | ArrayBufferView): string {
  const bytes =
    buffer instanceof ArrayBuffer
      ? new Uint8Array(buffer)
      : new Uint8Array(buffer.buffer, buffer.byteOffset, buffer.byteLength);
  let binary = '';
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function isJson(value: unknown): value is Json {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** Turns the `id` of each listed credential into bytes. */
function credentials(list: unknown): PublicKeyCredentialDescriptor[] | undefined {
  if (!Array.isArray(list)) return undefined;
  return list.filter(isJson).map((item) => ({
    ...(item as object),
    type: 'public-key',
    id: fromBase64url(String(item.id)),
  }));
}

export function creationOptions(options: unknown): PublicKeyCredentialCreationOptions {
  const json = isJson(options) && isJson(options.publicKey) ? options.publicKey : {};
  const user = isJson(json.user) ? json.user : {};
  const exclude = credentials(json.excludeCredentials);
  return {
    ...(json as object),
    challenge: fromBase64url(String(json.challenge)),
    user: { ...(user as object), id: fromBase64url(String(user.id)) },
    ...(exclude ? { excludeCredentials: exclude } : {}),
  } as PublicKeyCredentialCreationOptions;
}

export function requestOptions(options: unknown): PublicKeyCredentialRequestOptions {
  const json = isJson(options) && isJson(options.publicKey) ? options.publicKey : {};
  const allow = credentials(json.allowCredentials);
  return {
    ...(json as object),
    challenge: fromBase64url(String(json.challenge)),
    ...(allow ? { allowCredentials: allow } : {}),
  };
}

/** The answer as JSON, written by the browser where it can. */
export function answerJson(credential: PublicKeyCredential): Json {
  // Older browsers lack it.
  if (typeof credential.toJSON === 'function') {
    const written: unknown = credential.toJSON();
    if (isJson(written)) return written;
  }
  const response = credential.response;
  const common = {
    id: credential.id,
    rawId: toBase64url(credential.rawId),
    type: credential.type,
    clientExtensionResults: credential.getClientExtensionResults(),
  };
  if ('attestationObject' in response) {
    const made = response as AuthenticatorAttestationResponse;
    return {
      ...common,
      response: {
        clientDataJSON: toBase64url(made.clientDataJSON),
        attestationObject: toBase64url(made.attestationObject),
        transports: made.getTransports(),
      },
    };
  }
  const signed = response as AuthenticatorAssertionResponse;
  return {
    ...common,
    response: {
      clientDataJSON: toBase64url(signed.clientDataJSON),
      authenticatorData: toBase64url(signed.authenticatorData),
      signature: toBase64url(signed.signature),
      ...(signed.userHandle ? { userHandle: toBase64url(signed.userHandle) } : {}),
    },
  };
}

function notUsed(reason: unknown): never {
  // A DOMException, which is not an Error everywhere.
  const name =
    typeof reason === 'object' && reason !== null && 'name' in reason ? reason.name : undefined;
  if (name === 'InvalidStateError') throw new PasskeyNotUsed('exists');
  // Closed, timed out, or no passkey on the device: browsers do not say which.
  if (name === 'NotAllowedError' || name === 'AbortError') throw new PasskeyNotUsed('dismissed');
  throw reason;
}

/** Asks the device to make a passkey for these options. */
export async function createPasskey(options: unknown): Promise<Json> {
  const credential = await navigator.credentials
    .create({ publicKey: creationOptions(options) })
    .catch(notUsed);
  if (!(credential instanceof PublicKeyCredential)) throw new PasskeyNotUsed('dismissed');
  return answerJson(credential);
}

/** Asks the device to sign with one of its passkeys for these options. */
export async function signWithPasskey(options: unknown): Promise<Json> {
  const credential = await navigator.credentials
    .get({ publicKey: requestOptions(options) })
    .catch(notUsed);
  if (!(credential instanceof PublicKeyCredential)) throw new PasskeyNotUsed('dismissed');
  return answerJson(credential);
}
