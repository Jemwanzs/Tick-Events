import { useMemo, type ReactNode } from 'react';
import { encode } from 'uqr';

/**
 * A QR code drawn in the page itself: no image address, so the value stays here and the
 * security policy needs no exception. Dark on light in both themes, as scanners expect.
 */
export function QrCode({ value, label }: { value: string; label: string }): ReactNode {
  const { size, path } = useMemo(() => {
    // The standard asks for an empty border four squares wide.
    const code = encode(value, { ecc: 'M', border: 4 });
    const squares = code.data.flatMap((row, y) =>
      row.map((dark, x) => (dark ? `M${String(x)} ${String(y)}h1v1h-1z` : '')),
    );
    return { size: code.size, path: squares.join('') };
  }, [value]);
  return (
    <svg
      className="qr-code"
      role="img"
      aria-label={label}
      viewBox={`0 0 ${String(size)} ${String(size)}`}
      shapeRendering="crispEdges"
    >
      <path d={path} />
    </svg>
  );
}
