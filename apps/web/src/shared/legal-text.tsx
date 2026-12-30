import type { ReactNode } from 'react';

/** The words of a legal document as typed: a blank line starts a paragraph, and a line end is kept. */
export function LegalText({ body }: { body: string }): ReactNode {
  const paragraphs = body.split(/\n\s*\n/).filter((one) => one.trim() !== '');
  return (
    <div className="stack measure">
      {/* Paragraphs have no identity beyond their place, and the text never reorders. */}
      {paragraphs.map((paragraph, index) => (
        <p key={index}>
          {paragraph.split('\n').map((line, at) => (
            <span key={at}>
              {at > 0 && <br />}
              {line}
            </span>
          ))}
        </p>
      ))}
    </div>
  );
}
