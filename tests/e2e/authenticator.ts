import { createHmac } from 'node:crypto';

const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
const SECONDS = 30;

/** An authenticator app (RFC 6238), given the key as a page shows it. */
export class Authenticator {
  readonly #key: Buffer;
  #lastStep = 0;

  constructor(key: string) {
    const bits = Array.from(key.replaceAll(/\s/g, ''), (letter) => {
      const value = ALPHABET.indexOf(letter);
      if (value < 0) throw new Error('This is not a key for an authenticator app');
      return value.toString(2).padStart(5, '0');
    }).join('');
    this.#key = Buffer.from((bits.match(/.{8}/g) ?? []).map((byte) => parseInt(byte, 2)));
  }

  /** A code not given before. The API takes each once, and the next one a little early. */
  async code(): Promise<string> {
    const now = () => Math.floor(Date.now() / 1000 / SECONDS);
    const step = Math.max(now(), this.#lastStep + 1);
    while (now() < step - 1) await new Promise((resolve) => setTimeout(resolve, 200));
    this.#lastStep = step;
    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(step));
    const hash = createHmac('sha1', this.#key).update(counter).digest();
    const start = (hash.at(-1) ?? 0) & 0xf;
    const number = (hash.readUInt32BE(start) & 0x7fffffff) % 1_000_000;
    return String(number).padStart(6, '0');
  }
}
