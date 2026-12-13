import type { ReactNode } from 'react';
import { Button, Dialog, DialogTrigger, Heading, Modal, ModalOverlay } from 'react-aria-components';

import { messages } from '../../shared/messages';
import { Page } from '../../shared/page';
import { GalleryActions } from './gallery-actions';
import { GalleryForm } from './gallery-form';
import './gallery.css';

const text = messages.gallery;

// Full class names, so that Tailwind finds them in this file.
const colours = [
  ['bg', 'bg-bg'],
  ['surface', 'bg-surface'],
  ['surface-raised', 'bg-surface-raised'],
  ['text', 'bg-text'],
  ['text-muted', 'bg-text-muted'],
  ['link', 'bg-link'],
  ['border', 'bg-border'],
  ['border-input', 'bg-border-input'],
  ['action-bg', 'bg-action-bg'],
  ['action-text', 'bg-action-text'],
  ['focus', 'bg-focus'],
  ['success', 'bg-success'],
  ['warning', 'bg-warning'],
  ['error', 'bg-error'],
  ['info', 'bg-info'],
  ['header', 'bg-header'],
] as const;

const typeScale = [
  ['display', 'type-display'],
  ['h1', 'type-h1'],
  ['h2', 'type-h2'],
  ['h3', 'type-h3'],
  ['body', 'type-body'],
  ['small', 'type-small'],
] as const;

const shapes = [
  ['--radius-control', 'rounded-control'],
  ['--radius-card', 'rounded-card'],
  ['--radius-pill', 'rounded-pill'],
  ['--shadow-1', 'rounded-card shadow-1'],
  ['--shadow-2', 'rounded-card shadow-2'],
] as const;

/**
 * Developer reference for tokens and components. Present only in developer builds,
 * like the connection details, so visitors never reach it.
 */
export function GalleryPage(): ReactNode {
  return (
    <Page title={text.title}>
      <p className="measure">{text.introduction}</p>

      <section className="grid w-full gap-4" aria-labelledby="gallery-colours">
        <h2 id="gallery-colours">{text.colours}</h2>
        <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
          {colours.map(([name, className]) => (
            <li key={name} className="grid gap-2">
              <span
                className={`${className} gallery-swatch rounded-control border border-border`}
                aria-hidden="true"
              />
              <code>--color-{name}</code>
            </li>
          ))}
        </ul>
      </section>

      <section className="grid w-full gap-4" aria-labelledby="gallery-type">
        <h2 id="gallery-type">{text.type}</h2>
        <ul className="grid gap-4">
          {typeScale.map(([name, className]) => (
            <li key={name} className="grid gap-1">
              <code className="text-text-muted">--type-{name}</code>
              <span className={`gallery-${className}`}>{text.typeSample}</span>
            </li>
          ))}
        </ul>
      </section>

      <section className="grid w-full gap-4" aria-labelledby="gallery-shapes">
        <h2 id="gallery-shapes">{text.shapes}</h2>
        <ul className="grid grid-cols-2 gap-6 sm:grid-cols-4">
          {shapes.map(([name, className]) => (
            <li key={name} className="grid gap-2">
              <span
                className={`${className} gallery-swatch border border-border bg-surface-raised`}
                aria-hidden="true"
              />
              <code>{name}</code>
            </li>
          ))}
        </ul>
        <p className="numeric">{text.numericSample}</p>
      </section>

      <GalleryActions />

      <GalleryForm />

      <section className="grid w-full gap-4" aria-labelledby="gallery-components">
        <h2 id="gallery-components">{text.components}</h2>
        <p className="measure text-text-muted">{text.sampleNotice}</p>
        <DialogTrigger>
          <Button className="button">{text.openDialog}</Button>
          <ModalOverlay className="gallery-overlay" isDismissable>
            <Modal className="gallery-modal card bg-surface-raised shadow-2">
              <Dialog className="stack">
                {({ close }) => (
                  <>
                    <Heading slot="title">{text.dialogTitle}</Heading>
                    <p>{text.dialogBody}</p>
                    <Button className="button" onPress={close}>
                      {text.close}
                    </Button>
                  </>
                )}
              </Dialog>
            </Modal>
          </ModalOverlay>
        </DialogTrigger>
      </section>
    </Page>
  );
}
