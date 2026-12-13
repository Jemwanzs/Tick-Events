import { useState, type ReactNode } from 'react';

import { td } from '../../shared/i18n/developer';
import { Button } from '../../shared/ui/button';
import { ConfirmDialog, Dialog, Drawer } from '../../shared/ui/dialog';
import { Inbox, Plus } from '../../shared/ui/icons';
import { EmptyState, InlineAlert, ProgressBar, Skeleton } from '../../shared/ui/status';
import { showToast } from '../../shared/ui/toast';

/** Dialogs, side panel, toasts and status patterns. Sample content only. */
export function GalleryFeedback(): ReactNode {
  const [open, setOpen] = useState<'dialog' | 'confirm' | 'drawer'>();
  const [deleted, setDeleted] = useState(false);
  const [progress, setProgress] = useState(30);
  const close = (isOpen: boolean) => {
    if (!isOpen) setOpen(undefined);
  };

  return (
    <section className="grid w-full gap-6" aria-labelledby="gallery-components">
      <h2 id="gallery-components">{td('gallery.components')}</h2>
      <p className="measure text-text-muted">{td('gallery.sampleNotice')}</p>

      <div className="grid gap-3">
        <h3>{td('gallery.overlays')}</h3>
        <div className="flex flex-wrap gap-3">
          <Button
            onClick={() => {
              setOpen('dialog');
            }}
          >
            {td('gallery.openDialog')}
          </Button>
          <Button
            variant="danger"
            onClick={() => {
              setOpen('confirm');
            }}
          >
            {td('gallery.openConfirm')}
          </Button>
          <Button
            variant="secondary"
            onClick={() => {
              setOpen('drawer');
            }}
          >
            {td('gallery.openDrawer')}
          </Button>
        </div>
        {deleted && <InlineAlert tone="success" title={td('gallery.draftDeleted')} announce />}
        <Dialog title={td('gallery.dialogTitle')} isOpen={open === 'dialog'} onOpenChange={close}>
          <p>{td('gallery.dialogBody')}</p>
        </Dialog>
        <ConfirmDialog
          title={td('gallery.confirmTitle')}
          confirmLabel={td('gallery.danger')}
          isOpen={open === 'confirm'}
          onOpenChange={close}
          onConfirm={() => {
            setDeleted(true);
          }}
        >
          <p>{td('gallery.confirmBody')}</p>
        </ConfirmDialog>
        <Drawer title={td('gallery.drawerTitle')} isOpen={open === 'drawer'} onOpenChange={close}>
          <p>{td('gallery.drawerBody')}</p>
        </Drawer>
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.toasts')}</h3>
        <div className="flex flex-wrap gap-3">
          <Button
            variant="secondary"
            onClick={() => {
              showToast(td('gallery.toastSaved'), 'success');
            }}
          >
            {td('gallery.showSuccess')}
          </Button>
          <Button
            variant="secondary"
            onClick={() => {
              showToast(td('gallery.toastFailed'), 'error');
            }}
          >
            {td('gallery.showError')}
          </Button>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.alerts')}</h3>
        <InlineAlert tone="info" title={td('gallery.alertInfo')} />
        <InlineAlert tone="success" title={td('gallery.alertSuccess')} />
        <InlineAlert tone="warning" title={td('gallery.alertWarning')}>
          {td('gallery.alertWarningBody')}
        </InlineAlert>
        <InlineAlert tone="error" title={td('gallery.alertError')}>
          {td('gallery.alertErrorBody')}
        </InlineAlert>
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.progress')}</h3>
        <ProgressBar label={td('gallery.importing')} value={progress} max={100} />
        <div>
          <Button
            variant="secondary"
            onClick={() => {
              setProgress((value) => (value >= 100 ? 0 : value + 10));
            }}
          >
            {td('gallery.advance')}
          </Button>
        </div>
        <ProgressBar label={td('gallery.preparing')} />
        <Skeleton lines={3} />
      </div>

      <div className="grid gap-3">
        <h3>{td('gallery.emptyStates')}</h3>
        <EmptyState
          icon={Inbox}
          title={td('gallery.emptyTitle')}
          action={
            <Button icon={Plus} variant="secondary">
              {td('gallery.withIcon')}
            </Button>
          }
        >
          <p>{td('gallery.emptyBody')}</p>
        </EmptyState>
      </div>
    </section>
  );
}
