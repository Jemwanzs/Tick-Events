import { useState, type ReactNode } from 'react';

import { td } from '../../shared/i18n/developer';
import { Button, IconButton } from '../../shared/ui/button';
import { ArrowRight, Copy, Ellipsis, Pencil, Plus, Trash2 } from '../../shared/ui/icons';
import { ButtonLink, ExternalTextLink, TextLink } from '../../shared/ui/link';
import { ActionMenu, type MenuAction } from '../../shared/ui/menu';

const menuActions: readonly MenuAction[] = [
  { id: 'duplicate', label: td('gallery.duplicate'), icon: Copy },
  { id: 'rename', label: td('gallery.rename'), icon: Pencil },
  { id: 'archive', label: td('gallery.archive'), isDisabled: true },
  { id: 'delete', label: td('gallery.deleteEvent'), icon: Trash2, isDanger: true },
];

/** Buttons, links and menus in every state. Sample content only. */
export function GalleryActions(): ReactNode {
  const [pending, setPending] = useState(false);
  const [chosen, setChosen] = useState<string | undefined>();
  const choose = (id: string) => {
    setChosen(menuActions.find((action) => action.id === id)?.label);
  };

  return (
    <section className="grid w-full gap-6" aria-labelledby="gallery-actions">
      <h2 id="gallery-actions">{td('gallery.actions')}</h2>

      <div className="grid gap-3">
        <h3>{td('gallery.variants')}</h3>
        <div className="flex flex-wrap items-start gap-3">
          <Button>{td('gallery.primary')}</Button>
          <Button variant="secondary">{td('gallery.secondary')}</Button>
          <Button variant="quiet">{td('gallery.quiet')}</Button>
          <Button variant="danger" icon={Trash2}>
            {td('gallery.danger')}
          </Button>
          <Button variant="secondary" icon={Plus}>
            {td('gallery.withIcon')}
          </Button>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.states')}</h3>
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={pending}
            onChange={(event) => {
              setPending(event.target.checked);
            }}
          />
          {td('gallery.showPending')}
        </label>
        <div className="flex flex-wrap items-start gap-3">
          <Button isPending={pending} pendingLabel={td('gallery.saving')}>
            {td('gallery.primary')}
          </Button>
          <Button isDisabled>{td('gallery.disabledObvious')}</Button>
          <Button disabledReason={td('gallery.disabledReason')}>
            {td('gallery.disabledWithReason')}
          </Button>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.iconButtons')}</h3>
        <div className="flex flex-wrap gap-3">
          <IconButton label={td('gallery.edit')} icon={Pencil} />
          <IconButton label={td('gallery.copy')} icon={Copy} variant="secondary" />
          <IconButton label={td('gallery.remove')} icon={Trash2} variant="danger" />
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.links')}</h3>
        <p>
          <TextLink to="/">{td('gallery.internalLink')}</TextLink>
        </p>
        <p>
          <ExternalTextLink href="https://www.w3.org/TR/WCAG22/" newTab>
            {td('gallery.externalLink')}
          </ExternalTextLink>
        </p>
        <div>
          <ButtonLink to="/" variant="secondary" icon={ArrowRight}>
            {td('gallery.buttonLink')}
          </ButtonLink>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.menus')}</h3>
        <div className="flex flex-wrap gap-3">
          <ActionMenu label={td('gallery.menuLabel')} actions={menuActions} onAction={choose} />
          <ActionMenu
            label={td('gallery.moreActions')}
            icon={Ellipsis}
            hideLabel
            actions={menuActions}
            onAction={choose}
          />
        </div>
        <p role="status">
          {td('gallery.chosen')}: {chosen ?? td('gallery.nothingChosen')}
        </p>
      </div>
    </section>
  );
}
