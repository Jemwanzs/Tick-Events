import type { ReactNode } from 'react';
import { Dialog as AriaDialog, Heading, Modal, ModalOverlay } from 'react-aria-components';

import { messages } from '../messages';
import { Button, IconButton, type ButtonVariant } from './button';
import { X } from './icons';

/**
 * Dialogs and side panels, on React Aria: focus moves in, cannot leave, and
 * returns to the control that opened it; Escape closes; the page behind cannot
 * scroll. They load only with the screens that use them.
 *
 * Open one by passing isOpen and onOpenChange. Focus goes back to whatever had
 * it before, usually the button that opened it.
 */

type Content = ReactNode | ((close: () => void) => ReactNode);

interface ModalProps {
  title: string;
  children: Content;
  isOpen: boolean;
  onOpenChange: (isOpen: boolean) => void;
}

function openProps({ isOpen, onOpenChange }: Pick<ModalProps, 'isOpen' | 'onOpenChange'>) {
  return { isOpen, onOpenChange };
}

function Header({ title, close }: { title: string; close: () => void }): ReactNode {
  return (
    <div className="modal-header">
      <Heading slot="title" className="modal-title">
        {title}
      </Heading>
      <IconButton label={messages.actions.close} icon={X} onClick={close} />
    </div>
  );
}

/**
 * A dialog for a short task. Full screen on phones, centred from 640px. A click
 * outside closes it, so it must hold nothing that would be lost.
 */
export function Dialog({ title, children, ...rest }: ModalProps): ReactNode {
  return (
    <ModalOverlay className="modal-overlay" isDismissable {...openProps(rest)}>
      <Modal className="modal">
        <AriaDialog className="modal-dialog">
          {({ close }) => (
            <>
              <Header title={title} close={close} />
              <div className="modal-body">
                {typeof children === 'function' ? children(close) : children}
              </div>
            </>
          )}
        </AriaDialog>
      </Modal>
    </ModalOverlay>
  );
}

/**
 * A press on the backdrop would move focus to the page behind, where Escape and
 * Tab no longer reach the dialog. Keep focus where it is instead.
 */
function keepFocusOnBackdropPress(node: HTMLDivElement | null) {
  if (!node) return;
  const block = (event: MouseEvent) => {
    if (event.target === node) event.preventDefault();
  };
  node.addEventListener('mousedown', block);
  return () => {
    node.removeEventListener('mousedown', block);
  };
}

/**
 * Asks before an action that cannot be undone. Announced as an alert dialog;
 * a click outside does nothing, so the choice is deliberate. Focus starts on
 * Cancel, the safe choice.
 */
export function ConfirmDialog({
  title,
  children,
  confirmLabel,
  confirmVariant = 'danger',
  onConfirm,
  ...rest
}: ModalProps & {
  confirmLabel: string;
  confirmVariant?: ButtonVariant;
  onConfirm: () => void;
}): ReactNode {
  return (
    <ModalOverlay className="modal-overlay" ref={keepFocusOnBackdropPress} {...openProps(rest)}>
      <Modal className="modal modal-compact">
        <AriaDialog className="modal-dialog" role="alertdialog">
          {({ close }) => (
            <>
              <Heading slot="title" className="modal-title">
                {title}
              </Heading>
              <div className="modal-body">
                {typeof children === 'function' ? children(close) : children}
              </div>
              <div className="modal-actions">
                <Button variant="secondary" onClick={close} autoFocus>
                  {messages.actions.cancel}
                </Button>
                <Button
                  variant={confirmVariant}
                  onClick={() => {
                    onConfirm();
                    close();
                  }}
                >
                  {confirmLabel}
                </Button>
              </div>
            </>
          )}
        </AriaDialog>
      </Modal>
    </ModalOverlay>
  );
}

/**
 * A side panel for filters, details or a longer task beside the page. Comes
 * from the end edge (the right, in left-to-right languages); full width on
 * phones.
 */
export function Drawer({ title, children, ...rest }: ModalProps): ReactNode {
  return (
    <ModalOverlay className="modal-overlay drawer-overlay" isDismissable {...openProps(rest)}>
      <Modal className="drawer">
        <AriaDialog className="modal-dialog">
          {({ close }) => (
            <>
              <Header title={title} close={close} />
              <div className="modal-body">
                {typeof children === 'function' ? children(close) : children}
              </div>
            </>
          )}
        </AriaDialog>
      </Modal>
    </ModalOverlay>
  );
}
