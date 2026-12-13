import { useState, type ReactNode } from 'react';

import { messages } from '../../shared/messages';
import { Button, IconButton } from '../../shared/ui/button';
import { ArrowRight, Copy, Ellipsis, Pencil, Plus, Trash2 } from '../../shared/ui/icons';
import { ButtonLink, ExternalTextLink, TextLink } from '../../shared/ui/link';
import { ActionMenu, type MenuAction } from '../../shared/ui/menu';

const text = messages.gallery;

const menuActions: readonly MenuAction[] = [
  { id: 'duplicate', label: text.duplicate, icon: Copy },
  { id: 'rename', label: text.rename, icon: Pencil },
  { id: 'archive', label: text.archive, isDisabled: true },
  { id: 'delete', label: text.deleteEvent, icon: Trash2, isDanger: true },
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
      <h2 id="gallery-actions">{text.actions}</h2>

      <div className="grid gap-3">
        <h3>{text.variants}</h3>
        <div className="flex flex-wrap items-start gap-3">
          <Button>{text.primary}</Button>
          <Button variant="secondary">{text.secondary}</Button>
          <Button variant="quiet">{text.quiet}</Button>
          <Button variant="danger" icon={Trash2}>
            {text.danger}
          </Button>
          <Button variant="secondary" icon={Plus}>
            {text.withIcon}
          </Button>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{text.states}</h3>
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={pending}
            onChange={(event) => {
              setPending(event.target.checked);
            }}
          />
          {text.showPending}
        </label>
        <div className="flex flex-wrap items-start gap-3">
          <Button isPending={pending} pendingLabel={text.saving}>
            {text.primary}
          </Button>
          <Button isDisabled>{text.disabledObvious}</Button>
          <Button disabledReason={text.disabledReason}>{text.disabledWithReason}</Button>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{text.iconButtons}</h3>
        <div className="flex flex-wrap gap-3">
          <IconButton label={text.edit} icon={Pencil} />
          <IconButton label={text.copy} icon={Copy} variant="secondary" />
          <IconButton label={text.remove} icon={Trash2} variant="danger" />
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{text.links}</h3>
        <p>
          <TextLink to="/">{text.internalLink}</TextLink>
        </p>
        <p>
          <ExternalTextLink href="https://www.w3.org/TR/WCAG22/" newTab>
            {text.externalLink}
          </ExternalTextLink>
        </p>
        <div>
          <ButtonLink to="/" variant="secondary" icon={ArrowRight}>
            {text.buttonLink}
          </ButtonLink>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{text.menus}</h3>
        <div className="flex flex-wrap gap-3">
          <ActionMenu label={text.menuLabel} actions={menuActions} onAction={choose} />
          <ActionMenu
            label={text.moreActions}
            icon={Ellipsis}
            hideLabel
            actions={menuActions}
            onAction={choose}
          />
        </div>
        <p role="status">
          {text.chosen}: {chosen ?? text.nothingChosen}
        </p>
      </div>
    </section>
  );
}
