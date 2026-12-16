import type { ReactNode } from 'react';

import { td } from '../../shared/i18n/developer';
import { Page } from '../../shared/page';
import { TextLink } from '../../shared/ui/link';
import { GalleryActions } from './gallery-actions';
import { GalleryDashboard } from './gallery-dashboard';
import { GalleryEditing } from './gallery-editing';
import { GalleryFeedback } from './gallery-feedback';
import { GalleryForm } from './gallery-form';
import { GalleryRegister } from './gallery-register';
import './gallery.css';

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
  ['admit-bg', 'bg-admit-bg'],
  ['deny-bg', 'bg-deny-bg'],
  ['chart', 'bg-chart'],
  ['header', 'bg-header'],
] as const;

// Brand colours are for brand moments, not components (DESIGN_TOKENS.md).
const brandColours = [
  ['pink', 'bg-brand-pink'],
  ['magenta', 'bg-brand-magenta'],
  ['orange', 'bg-brand-orange'],
  ['amber', 'bg-brand-amber'],
  ['midnight', 'bg-brand-midnight'],
  ['ivory', 'bg-brand-ivory'],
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
    <Page title={td('gallery.title')}>
      <p className="measure">{td('gallery.introduction')}</p>

      <section className="grid w-full gap-3" aria-labelledby="gallery-layouts">
        <h2 id="gallery-layouts">{td('gallery.layouts')}</h2>
        <ul className="grid gap-2">
          <li>
            <TextLink to="/preview/public">{td('gallery.publicPreview')}</TextLink>
          </li>
          <li>
            <TextLink to="/preview/workspace">{td('gallery.workspacePreview')}</TextLink>
          </li>
          <li>
            <TextLink to="/preview/console">{td('gallery.consolePreview')}</TextLink>
          </li>
          <li>
            <TextLink to="/preview/attendee">{td('gallery.attendeePreview')}</TextLink>
          </li>
          <li>
            <TextLink to="/preview/scanner">{td('gallery.scannerPreview')}</TextLink>
          </li>
        </ul>
      </section>

      <section className="grid w-full gap-4" aria-labelledby="gallery-colours">
        <h2 id="gallery-colours">{td('gallery.colours')}</h2>
        <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
          {colours.map(([name, className]) => (
            <li key={name} className="grid gap-2">
              <span
                className={`${className} gallery-swatch rounded-control border border-border`}
                aria-hidden="true"
              />
              <code>{`--color-${name}`}</code>
            </li>
          ))}
        </ul>
      </section>

      <section className="grid w-full gap-4" aria-labelledby="gallery-brand">
        <h2 id="gallery-brand">{td('gallery.brandColours')}</h2>
        <p className="measure text-text-muted">{td('gallery.brandNote')}</p>
        <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
          {brandColours.map(([name, className]) => (
            <li key={name} className="grid gap-2">
              <span
                className={`${className} gallery-swatch rounded-control border border-border`}
                aria-hidden="true"
              />
              <code>{`--brand-${name}`}</code>
            </li>
          ))}
        </ul>
        <div className="grid gap-2">
          <span className="brand-band rounded-pill" aria-hidden="true" />
          <code>{'--gradient-brand'}</code>
        </div>
      </section>

      <section className="grid w-full gap-4" aria-labelledby="gallery-type">
        <h2 id="gallery-type">{td('gallery.type')}</h2>
        <ul className="grid gap-4">
          {typeScale.map(([name, className]) => (
            <li key={name} className="grid gap-1">
              <code className="text-text-muted">{`--type-${name}`}</code>
              <span className={`gallery-${className}`}>{td('gallery.typeSample')}</span>
            </li>
          ))}
        </ul>
      </section>

      <section className="grid w-full gap-4" aria-labelledby="gallery-shapes">
        <h2 id="gallery-shapes">{td('gallery.shapes')}</h2>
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
        <p className="numeric">{td('gallery.numericSample')}</p>
      </section>

      <GalleryActions />

      <GalleryForm />

      <GalleryEditing />

      <GalleryFeedback />

      <GalleryRegister />

      <GalleryDashboard />
    </Page>
  );
}
