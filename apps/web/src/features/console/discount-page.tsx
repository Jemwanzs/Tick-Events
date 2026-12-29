import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError, apiSend } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { DISCOUNTS_REQUEST, mayReadDiscounts } from './discount-rights';
import {
  appliesName,
  discountFor,
  discountProblem,
  DiscountState,
  discountValue,
} from './discounts-page';
import { discountHistoryQuery, discountQuery, type DiscountEntry } from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** One discount: its terms, where its approval stands, and its history (D-324). */
export function DiscountPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = mayReadDiscounts(may);
  const { data, error, refetch } = useQuery({ ...discountQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.discounts')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.discounts')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const endable =
    may(DISCOUNTS_REQUEST) && (data.state === 'scheduled' || data.state === 'in_force');
  return (
    <ConsolePage
      title={tc('console.discounts.rowLabel', { reference: data.reference })}
      actions={endable && <End discount={data} />}
    >
      <p>
        <TextLink to={`${consoleBase}/discounts`}>{tc('console.discounts.back')}</TextLink>
      </p>
      <Where discount={data} />
      <section className="stack" aria-labelledby="discount-terms">
        <h2 id="discount-terms">{tc('console.discount.terms')}</h2>
        <p>{tc('console.discount.termsHint')}</p>
        <DescriptionList
          items={[
            { label: tc('console.discounts.reference'), value: <code>{data.reference}</code> },
            {
              label: tc('console.registers.status'),
              value: <DiscountState state={data.state} />,
            },
            { label: tc('console.features.description'), value: data.description },
            { label: tc('console.discounts.value'), value: discountValue(data) },
            { label: tc('console.quote.applies'), value: appliesName(data.applies) },
            {
              label: tc('console.discounts.for'),
              value: data.tenantId ? (
                <TextLink to={`${consoleBase}/tenants/${data.tenantId}`}>
                  {discountFor(data)}
                </TextLink>
              ) : (
                discountFor(data)
              ),
            },
            ...(typeof data.basisPoints === 'number' && data.currency
              ? [{ label: tc('console.discount.onlyIn'), value: data.currency }]
              : []),
            { label: tc('console.quote.priority'), value: data.priority },
            {
              label: tc('console.quote.stacks'),
              value: tc(data.stacks ? 'console.discount.yes' : 'console.discount.no'),
            },
            { label: tc('console.discounts.starts'), value: <Moment at={data.startsAt} /> },
            {
              label: tc('console.discounts.ends'),
              value: data.endsAt ? <Moment at={data.endsAt} /> : tc('console.discounts.noEnd'),
            },
            {
              label: tc('console.discounts.usesLimit'),
              value: data.usesLimit ?? tc('console.discount.noLimit'),
            },
            { label: tc('console.approval.reason'), value: data.reason },
            {
              label: tc('console.approval.by'),
              value: (
                <>
                  {data.createdBy ?? '–'} · <Moment at={data.createdAt} />
                </>
              ),
            },
            ...(data.approvedAt
              ? [
                  {
                    label: tc('console.discount.approvedAt'),
                    value: <Moment at={data.approvedAt} />,
                  },
                ]
              : []),
            ...(data.endedAt
              ? [{ label: tc('console.discount.endedAt'), value: <Moment at={data.endedAt} /> }]
              : []),
          ]}
        />
      </section>
      <RecordHistory
        query={discountHistoryQuery(person, data.id)}
        title={tc('console.market.activity')}
        empty={tc('console.market.activityNone')}
      />
    </ConsolePage>
  );
}

/** Where its approval stands, with the request to open. */
function Where({ discount }: { discount: DiscountEntry }): ReactNode {
  const request = discount.requestId && (
    <TextLink to={`${consoleBase}/approvals/${discount.requestId}`}>
      {tc('console.discount.openRequest')}
    </TextLink>
  );
  if (discount.state === 'pending') {
    return (
      <InlineAlert tone="warning" title={tc('console.discount.state.pending')}>
        {tc('console.discount.pendingHint')} {request}
      </InlineAlert>
    );
  }
  if (discount.state === 'not_approved') {
    return (
      <InlineAlert tone="info" title={tc('console.discount.state.not_approved')}>
        {tc('console.discount.notApprovedHint')} {request}
      </InlineAlert>
    );
  }
  return null;
}

function End({ discount }: { discount: DiscountEntry }): ReactNode {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button
        variant="danger"
        onClick={() => {
          setOpen(true);
        }}
      >
        {tc('console.discount.end')}
      </Button>
      <Dialog title={tc('console.discount.end')} isOpen={open} onOpenChange={setOpen}>
        {(close) => <EndForm discount={discount} onDone={close} />}
      </Dialog>
    </>
  );
}

function EndForm({ discount, onDone }: { discount: DiscountEntry; onDone: () => void }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        if (!reason.trim()) {
          setFault(tc('console.change.problems.reason'));
          return;
        }
        setFault(undefined);
        void run(
          async () => {
            try {
              await apiSend('post', ['/api/v1/staff/discounts/{id}/end', discount.id], {
                version: discount.version,
                reason: reason.trim(),
              });
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(discountProblem(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.discount.ended', { reference: discount.reference }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      <p>{tc('console.discount.endHint')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <ReasonInput id="discount-end-reason" value={reason} onChange={setReason} />
      <div>
        <Button
          type="submit"
          variant="danger"
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc('console.discount.end')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
