import { useState, type ReactNode } from 'react';

import { messages } from '../../shared/messages';
import { Button } from '../../shared/ui/button';
import { ConfirmDialog, Dialog, Drawer } from '../../shared/ui/dialog';
import { Inbox, Plus } from '../../shared/ui/icons';
import { EmptyState, InlineAlert, ProgressBar, Skeleton } from '../../shared/ui/status';
import { showToast } from '../../shared/ui/toast';

const text = messages.gallery;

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
      <h2 id="gallery-components">{text.components}</h2>
      <p className="measure text-text-muted">{text.sampleNotice}</p>

      <div className="grid gap-3">
        <h3>{text.overlays}</h3>
        <div className="flex flex-wrap gap-3">
          <Button
            onClick={() => {
              setOpen('dialog');
            }}
          >
            {text.openDialog}
          </Button>
          <Button
            variant="danger"
            onClick={() => {
              setOpen('confirm');
            }}
          >
            {text.openConfirm}
          </Button>
          <Button
            variant="secondary"
            onClick={() => {
              setOpen('drawer');
            }}
          >
            {text.openDrawer}
          </Button>
        </div>
        {deleted && <InlineAlert tone="success" title={text.draftDeleted} announce />}
        <Dialog title={text.dialogTitle} isOpen={open === 'dialog'} onOpenChange={close}>
          <p>{text.dialogBody}</p>
        </Dialog>
        <ConfirmDialog
          title={text.confirmTitle}
          confirmLabel={text.danger}
          isOpen={open === 'confirm'}
          onOpenChange={close}
          onConfirm={() => {
            setDeleted(true);
          }}
        >
          <p>{text.confirmBody}</p>
        </ConfirmDialog>
        <Drawer title={text.drawerTitle} isOpen={open === 'drawer'} onOpenChange={close}>
          <p>{text.drawerBody}</p>
        </Drawer>
      </div>

      <div className="grid gap-3">
        <h3>{text.toasts}</h3>
        <div className="flex flex-wrap gap-3">
          <Button
            variant="secondary"
            onClick={() => {
              showToast(text.toastSaved, 'success');
            }}
          >
            {text.showSuccess}
          </Button>
          <Button
            variant="secondary"
            onClick={() => {
              showToast(text.toastFailed, 'error');
            }}
          >
            {text.showError}
          </Button>
        </div>
      </div>

      <div className="grid gap-3">
        <h3>{text.alerts}</h3>
        <InlineAlert tone="info" title={text.alertInfo} />
        <InlineAlert tone="success" title={text.alertSuccess} />
        <InlineAlert tone="warning" title={text.alertWarning}>
          {text.alertWarningBody}
        </InlineAlert>
        <InlineAlert tone="error" title={text.alertError}>
          {text.alertErrorBody}
        </InlineAlert>
      </div>

      <div className="grid gap-3">
        <h3>{text.progress}</h3>
        <ProgressBar label={text.importing} value={progress} max={100} />
        <div>
          <Button
            variant="secondary"
            onClick={() => {
              setProgress((value) => (value >= 100 ? 0 : value + 10));
            }}
          >
            {text.advance}
          </Button>
        </div>
        <ProgressBar label={text.preparing} />
        <Skeleton lines={3} />
      </div>

      <div className="grid gap-3">
        <h3>{text.emptyStates}</h3>
        <EmptyState
          icon={Inbox}
          title={text.emptyTitle}
          action={
            <Button icon={Plus} variant="secondary">
              {text.withIcon}
            </Button>
          }
        >
          <p>{text.emptyBody}</p>
        </EmptyState>
      </div>
    </section>
  );
}
