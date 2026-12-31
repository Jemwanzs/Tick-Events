import { infiniteQueryOptions, keepPreviousData, queryOptions } from '@tanstack/react-query';

import { ApiError, apiGet, type ApiBody } from '../../shared/api/client';

export type StaffAccess = ApiBody<'/api/v1/staff/access'>;
export type PlatformRecord = ApiBody<'/api/v1/staff/audit'>['items'][number];
export type PlatformSetting = ApiBody<'/api/v1/staff/settings'>['items'][number];
export type ApprovalRequest = ApiBody<'/api/v1/staff/approvals/{id}'>;
export type StaffMember = ApiBody<'/api/v1/staff/members/{id}'>;
export type StaffInvitation = ApiBody<'/api/v1/staff/invitations'>['items'][number];
export type Listing = 'open' | 'closed';

/** What is kept about the console carries the person's id, so nobody else is shown it. */
export function consoleKey(person: string) {
  return ['console', person] as const;
}

function isAccess(body: Partial<StaffAccess>): boolean {
  return Array.isArray(body.roles) && Array.isArray(body.permissions);
}

function hasItems(body: { items?: unknown }): boolean {
  return Array.isArray(body.items);
}

/** A refusal does not change by asking again at once. */
function retry(failures: number, error: unknown): boolean {
  return failures < 2 && !(error instanceof ApiError && (error.status ?? 500) < 500);
}

/** The caller's platform roles. Asked again whenever the console comes back into view. */
export function staffAccessQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'access'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/access', isAccess, signal),
    retry,
  });
}

export function platformHistoryQuery(person: string) {
  return infiniteQueryOptions({
    queryKey: [...consoleKey(person), 'audit'],
    queryFn: ({ signal, pageParam }) =>
      apiGet('/api/v1/staff/audit', hasItems, signal, { before: pageParam }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }) => (more ? items.at(-1)?.id : undefined),
    retry,
  });
}

export function settingsQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'settings'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/settings', hasItems, signal),
    retry,
  });
}

interface RecordPage {
  items: PlatformRecord[];
  more: boolean;
}

/** Platform history about one thing, newest first, a page at a time. */
function recordPages(
  queryKey: readonly unknown[],
  page: (signal: AbortSignal, before: string | undefined) => Promise<RecordPage>,
) {
  return infiniteQueryOptions({
    queryKey,
    queryFn: ({ signal, pageParam }) => page(signal, pageParam),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }: RecordPage) => (more ? items.at(-1)?.id : undefined),
    retry,
  });
}

export type RecordsQuery = ReturnType<typeof recordPages>;

export function settingHistoryQuery(person: string, key: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'settings', key, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/settings/{key}/history', key], hasItems, signal, { before }),
  );
}

export function staffMembersQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'staff'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/members', hasItems, signal),
    retry,
  });
}

function isMember(body: Partial<StaffMember>): boolean {
  return typeof body.id === 'string' && Array.isArray(body.roles);
}

export function staffMemberQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'staff', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/members/{id}', id], isMember, signal),
    retry,
  });
}

export function staffMemberHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'staff', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/members/{id}/history', id], hasItems, signal, { before }),
  );
}

/** Invitations to the staff, newest first, a page at a time. */
export function staffInvitationsQuery(person: string) {
  return infiniteQueryOptions({
    queryKey: [...consoleKey(person), 'staff-invitations'],
    queryFn: ({ signal, pageParam }) =>
      apiGet('/api/v1/staff/invitations', hasItems, signal, { before: pageParam }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }) => (more ? items.at(-1)?.id : undefined),
    retry,
  });
}

/** Every list and request together, so that one change refreshes them all. */
export function approvalsKey(person: string) {
  return [...consoleKey(person), 'approvals'] as const;
}

export function approvalsQuery(person: string, status: Listing) {
  return infiniteQueryOptions({
    queryKey: [...approvalsKey(person), 'list', status],
    queryFn: ({ signal, pageParam }) =>
      apiGet('/api/v1/staff/approvals', hasItems, signal, { status, before: pageParam }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }) => (more ? items.at(-1)?.id : undefined),
    retry,
  });
}

function isRequest(body: Partial<ApprovalRequest>): boolean {
  return typeof body.id === 'string' && Array.isArray(body.allowed) && Array.isArray(body.steps);
}

export function approvalQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...approvalsKey(person), 'one', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/approvals/{id}', id], isRequest, signal),
    retry,
  });
}

export type TenantSummary = ApiBody<'/api/v1/staff/tenants'>['items'][number];
export type TenantProfile = ApiBody<'/api/v1/staff/tenants/{id}'>;
export type TenantOwner = TenantProfile['owners'][number];

export interface TenantFilter {
  search: string;
  /** Empty for every state. */
  state: string;
  sort: 'name' | 'created' | 'lastActive';
  /** Counted from 1. */
  page: number;
}

function isRegisterPage(body: { items?: unknown; total?: unknown; size?: unknown }): boolean {
  return (
    Array.isArray(body.items) && typeof body.total === 'number' && typeof body.size === 'number'
  );
}

/** One page of the register. The page before stays on screen while the next comes. */
export function tenantsQuery(person: string, filter: TenantFilter) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'tenants', filter],
    queryFn: ({ signal }) =>
      // Empty parts are left out of the address.
      apiGet('/api/v1/staff/tenants', isRegisterPage, signal, {
        search: filter.search,
        state: filter.state,
        sort: filter.sort,
        page: String(filter.page),
      }),
    placeholderData: keepPreviousData,
    retry,
  });
}

function isTenantProfile(body: Partial<TenantProfile>): boolean {
  return typeof body.tenant === 'object' && Array.isArray(body.owners);
}

export function tenantQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'tenants', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/tenants/{id}', id], isTenantProfile, signal),
    retry,
  });
}

export function tenantHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'tenants', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/tenants/{id}/history', id], hasItems, signal, { before }),
  );
}

export type PersonSummary = ApiBody<'/api/v1/staff/people'>['items'][number];
export type PersonProfile = ApiBody<'/api/v1/staff/people/{id}'>;
export type PersonWorkspace = PersonProfile['workspaces'][number];

export interface PersonFilter {
  search: string;
  /** Empty for every state. */
  state: string;
  /** Empty for everyone, `true` for staff only, `false` for everyone else. */
  staff: '' | 'true' | 'false';
  sort: 'name' | 'registered' | 'lastActive';
  /** Counted from 1. */
  page: number;
}

/** One page of the register of people. The page before stays on screen while the next comes. */
export function peopleQuery(person: string, filter: PersonFilter) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'people', filter],
    queryFn: ({ signal }) =>
      // Empty parts are left out of the address.
      apiGet('/api/v1/staff/people', isRegisterPage, signal, {
        search: filter.search,
        state: filter.state,
        staff: filter.staff,
        sort: filter.sort,
        page: String(filter.page),
      }),
    placeholderData: keepPreviousData,
    retry,
  });
}

function isPersonProfile(body: Partial<PersonProfile>): boolean {
  return typeof body.person === 'object' && Array.isArray(body.workspaces);
}

export function personQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'people', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/people/{id}', id], isPersonProfile, signal),
    retry,
  });
}

export function personHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'people', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/people/{id}/history', id], hasItems, signal, { before }),
  );
}

export type CurrencyEntry = ApiBody<'/api/v1/staff/currencies'>['items'][number];
export type Currencies = ApiBody<'/api/v1/staff/currencies'>;
export type LanguageEntry = ApiBody<'/api/v1/staff/languages'>['items'][number];
export type MarketEntry = ApiBody<'/api/v1/staff/markets'>['items'][number];
export type MarketSettings = MarketEntry['settings'];
export type MarketProfile = ApiBody<'/api/v1/staff/markets/{id}'>;
export type MarketPrerequisite = MarketProfile['prerequisites'][number];

/** The currencies that may be offered (D-294), and every ISO 4217 code that may be added. */
export function currenciesQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'currencies'],
    queryFn: ({ signal }) =>
      apiGet(
        '/api/v1/staff/currencies',
        (body) => Array.isArray(body.items) && Array.isArray(body.known),
        signal,
      ),
    retry,
  });
}

export function currencyHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'currencies', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/currencies/{id}/history', id], hasItems, signal, { before }),
  );
}

export function languagesQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'languages'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/languages', hasItems, signal),
    retry,
  });
}

export function languageHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'languages', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/languages/{id}/history', id], hasItems, signal, { before }),
  );
}

export function marketsQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'markets'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/markets', hasItems, signal),
    retry,
  });
}

function isMarketProfile(body: Partial<MarketProfile>): boolean {
  return (
    typeof body.market === 'object' &&
    Array.isArray(body.prerequisites) &&
    Array.isArray(body.moves)
  );
}

export function marketQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'markets', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/markets/{id}', id], isMarketProfile, signal),
    retry,
  });
}

export function marketHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'markets', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/markets/{id}/history', id], hasItems, signal, { before }),
  );
}

export type Integrations = ApiBody<'/api/v1/staff/integrations'>;
export type IntegrationEntry = Integrations['items'][number];
export type IntegrationSettings = IntegrationEntry['settings'];
export type IntegrationProfile = ApiBody<'/api/v1/staff/integrations/{id}'>;

/** The integration register (D-296), with the categories and environments an entry may have. */
export function integrationsQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'integrations'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/integrations', hasItems, signal),
    retry,
  });
}

function isIntegrationProfile(body: Partial<IntegrationProfile>): boolean {
  return typeof body.integration === 'object';
}

/** One entry. Its credentials are named by their fields: no answer holds a value. */
export function integrationQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'integrations', id],
    queryFn: ({ signal }) =>
      apiGet(['/api/v1/staff/integrations/{id}', id], isIntegrationProfile, signal),
    retry,
  });
}

export function integrationHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'integrations', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/integrations/{id}/history', id], hasItems, signal, { before }),
  );
}

export type Plans = ApiBody<'/api/v1/staff/plans'>;
export type PlanEntry = Plans['items'][number];
export type PlanCatalogue = Plans['catalogue'];
export type PlanProfile = ApiBody<'/api/v1/staff/plans/{id}'>;
export type VersionEntry = PlanProfile['versions'][number];
export type PlanVersion = ApiBody<'/api/v1/staff/plans/{id}/versions/{version}'>;
export type PlanTerms = PlanVersion['terms'];

/** Every plan (D-304), with what their terms may say. */
export function plansQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'plans'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/plans', hasItems, signal),
    retry,
  });
}

function isPlanProfile(body: Partial<PlanProfile>): boolean {
  return typeof body.plan === 'object' && Array.isArray(body.versions);
}

/** One plan and its versions, newest first. */
export function planQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'plans', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/plans/{id}', id], isPlanProfile, signal),
    retry,
  });
}

function isPlanVersion(body: Partial<PlanVersion>): boolean {
  return typeof body.terms === 'object' && typeof body.state === 'string';
}

/** One version with all its terms. */
export function planVersionQuery(person: string, plan: string, version: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'plans', plan, 'versions', version],
    queryFn: ({ signal }) =>
      apiGet(['/api/v1/staff/plans/{id}/versions/{version}', plan, version], isPlanVersion, signal),
    retry,
  });
}

export function planHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'plans', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/plans/{id}/history', id], hasItems, signal, { before }),
  );
}

export type Subscriptions = ApiBody<'/api/v1/staff/subscriptions'>;
export type SubscriptionRegisterEntry = Subscriptions['items'][number];
export type WorkspacePlan = ApiBody<'/api/v1/staff/subscriptions/{tenant}'>;
export type SubscriptionRecord = WorkspacePlan['subscriptions'][number];
export type PlanOffer = WorkspacePlan['offers'][number];
export type EntitlementAnswer = WorkspacePlan['entitlements']['items'][number];

/** Every workspace with the plan in force now (D-305). */
export function subscriptionsQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'subscriptions'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/subscriptions', hasItems, signal),
    retry,
  });
}

function isWorkspacePlan(body: Partial<WorkspacePlan>): boolean {
  return (
    Array.isArray(body.subscriptions) &&
    typeof body.entitlements === 'object' &&
    Array.isArray(body.offers)
  );
}

/** One workspace's subscriptions and what its plan includes now. */
export function workspacePlanQuery(person: string, tenant: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'subscriptions', tenant],
    queryFn: ({ signal }) =>
      apiGet(['/api/v1/staff/subscriptions/{tenant}', tenant], isWorkspacePlan, signal),
    retry,
  });
}

export type FeatureEntry = ApiBody<'/api/v1/staff/features'>['items'][number];
export type FeatureProfile = ApiBody<'/api/v1/staff/features/{id}'>;
export type FeatureRule = FeatureProfile['rules'][number];

/** Every feature flag (D-150, D-321). */
export function featuresQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'features'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/features', hasItems, signal),
    retry,
  });
}

function isFeatureProfile(body: Partial<FeatureProfile>): boolean {
  return typeof body.feature === 'object' && Array.isArray(body.rules);
}

/** One flag and its rules, in the order they decide. */
export function featureQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'features', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/features/{id}', id], isFeatureProfile, signal),
    retry,
  });
}

export function featureHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'features', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/features/{id}/history', id], hasItems, signal, { before }),
  );
}

export type DiscountEntry = ApiBody<'/api/v1/staff/discounts'>['items'][number];

/** Every discount, newest first (D-324). */
export function discountsQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'discounts'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/discounts', hasItems, signal),
    retry,
  });
}

function isDiscount(body: Partial<DiscountEntry>): boolean {
  return typeof body.reference === 'string' && typeof body.state === 'string';
}

export function discountQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'discounts', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/discounts/{id}', id], isDiscount, signal),
    retry,
  });
}

export function discountHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'discounts', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/discounts/{id}/history', id], hasItems, signal, { before }),
  );
}

export type LegalDocuments = ApiBody<'/api/v1/staff/legal'>;
export type LegalEntry = LegalDocuments['items'][number];
export type LegalCatalogue = LegalDocuments['catalogue'];
export type LegalProfile = ApiBody<'/api/v1/staff/legal/{id}'>;
export type LegalVersionEntry = LegalProfile['versions'][number];
export type LegalVersion = ApiBody<'/api/v1/staff/legal/{id}/versions/{version}'>;
export type LegalWords = LegalVersion['words'];

/** Every legal document (D-325), with what they may say. */
export function legalDocumentsQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'legal'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/legal', hasItems, signal),
    retry,
  });
}

function isLegalProfile(body: Partial<LegalProfile>): boolean {
  return typeof body.document === 'object' && Array.isArray(body.versions);
}

/** One legal document and its versions, newest first. */
export function legalDocumentQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'legal', id],
    queryFn: ({ signal }) => apiGet(['/api/v1/staff/legal/{id}', id], isLegalProfile, signal),
    retry,
  });
}

function isLegalVersion(body: Partial<LegalVersion>): boolean {
  return typeof body.words === 'object' && typeof body.state === 'string';
}

/** One version with its words. */
export function legalVersionQuery(person: string, document: string, version: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'legal', document, 'versions', version],
    queryFn: ({ signal }) =>
      apiGet(
        ['/api/v1/staff/legal/{id}/versions/{version}', document, version],
        isLegalVersion,
        signal,
      ),
    retry,
  });
}

export function legalHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'legal', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/legal/{id}/history', id], hasItems, signal, { before }),
  );
}

export type VerificationSetup = ApiBody<'/api/v1/staff/verification'>;
export type OrganizerTypeEntry = VerificationSetup['types'][number];
export type RequirementEntry = VerificationSetup['requirements'][number];

function isVerificationSetup(body: Partial<VerificationSetup>): boolean {
  return Array.isArray(body.types) && Array.isArray(body.requirements);
}

/** Every organizer type and verification requirement (D-327). */
export function verificationQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'verification'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/verification', isVerificationSetup, signal),
    retry,
  });
}

/** Who an organizer is, to find what they are asked for. */
export interface Circumstances {
  organizerType: string;
  country: string;
  planReference: string;
  sellsTickets: boolean;
}

/** The active requirements that apply in these circumstances. */
export function applicableQuery(person: string, circumstances: Circumstances) {
  const { organizerType, country, planReference, sellsTickets } = circumstances;
  return queryOptions({
    queryKey: [...consoleKey(person), 'verification', 'applicable', circumstances],
    queryFn: ({ signal }) =>
      apiGet('/api/v1/staff/verification/applicable', hasItems, signal, {
        organizerType,
        country,
        planReference,
        sellsTickets: sellsTickets ? 'true' : undefined,
      }),
    retry,
  });
}

export function verificationHistoryQuery(person: string, id: string): RecordsQuery {
  return recordPages([...consoleKey(person), 'verification', id, 'history'], (signal, before) =>
    apiGet(['/api/v1/staff/verification/history/{id}', id], hasItems, signal, { before }),
  );
}

export type CaseEntry = ApiBody<'/api/v1/staff/verification/cases'>['items'][number];
export type CaseProfile = ApiBody<'/api/v1/staff/verification/cases/{id}'>;
export type CaseStepEntry = CaseProfile['steps'][number];
export type ReviewerEntry = ApiBody<'/api/v1/staff/verification/reviewers'>['items'][number];

/** Which cases the queue shows. */
export interface CaseFilter {
  /** Empty for every status. */
  status: string;
  /** Empty for anyone's. */
  assigned: '' | 'me' | 'nobody';
  /** Counted from 1. */
  page: number;
}

/** How many cases the API answers at a time. */
export const CASE_PAGE = 50;

function isCasePage(body: { items?: unknown; total?: unknown }): boolean {
  return Array.isArray(body.items) && typeof body.total === 'number';
}

/** One page of the verification queue (D-328). The page before stays while the next comes. */
export function verificationCasesQuery(person: string, filter: CaseFilter) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'verification', 'cases', filter],
    queryFn: ({ signal }) =>
      apiGet('/api/v1/staff/verification/cases', isCasePage, signal, {
        status: filter.status,
        assigned: filter.assigned,
        page: String(filter.page),
      }),
    placeholderData: keepPreviousData,
    retry,
  });
}

function isCaseProfile(body: Partial<CaseProfile>): boolean {
  return (
    typeof body.case === 'object' &&
    Array.isArray(body.requirements) &&
    Array.isArray(body.steps) &&
    Array.isArray(body.allowed)
  );
}

/** One case: what it asks for, every step taken, and the steps the reader may take. */
export function verificationCaseQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'verification', 'cases', id],
    queryFn: ({ signal }) =>
      apiGet(['/api/v1/staff/verification/cases/{id}', id], isCaseProfile, signal),
    retry,
  });
}

/** The staff a case may be assigned to. */
export function verificationReviewersQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'verification', 'reviewers'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/verification/reviewers', hasItems, signal),
    retry,
  });
}

export type SupportCaseEntry = ApiBody<'/api/v1/staff/support/cases'>['items'][number];
export type SupportProfile = ApiBody<'/api/v1/staff/support/cases/{id}'>;
export type SupportMessageEntry = SupportProfile['messages'][number];
export type SupportNoteEntry = SupportProfile['notes'][number];
export type SupportEventEntry = SupportProfile['events'][number];

/** Which cases the support queue shows. Empty means any. */
export interface SupportFilter {
  /** A status, or `active` for every one not resolved or closed. */
  status: string;
  category: string;
  priority: string;
  assigned: '' | 'me' | 'nobody';
  /** Words in the subject, or a reference such as S-12. */
  q: string;
  /** Counted from 1. */
  page: number;
}

/** How many cases the API answers at a time. */
export const SUPPORT_PAGE = 50;

/** One page of the support queue (D-329). The page before stays while the next comes. */
export function supportCasesQuery(person: string, filter: SupportFilter) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'support', 'cases', filter],
    queryFn: ({ signal }) =>
      apiGet('/api/v1/staff/support/cases', isCasePage, signal, {
        status: filter.status,
        category: filter.category,
        priority: filter.priority,
        assigned: filter.assigned,
        q: filter.q.trim(),
        page: String(filter.page),
      }),
    placeholderData: keepPreviousData,
    retry,
  });
}

function isSupportProfile(body: Partial<SupportProfile>): boolean {
  return (
    typeof body.case === 'object' &&
    Array.isArray(body.messages) &&
    Array.isArray(body.notes) &&
    Array.isArray(body.events) &&
    Array.isArray(body.allowed)
  );
}

/** One support case with its messages, internal notes, history and the steps it allows. */
export function supportCaseQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'support', 'cases', id],
    queryFn: ({ signal }) =>
      apiGet(['/api/v1/staff/support/cases/{id}', id], isSupportProfile, signal),
    retry,
  });
}

/** The staff a support case may be assigned to. */
export function supportAgentsQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'support', 'agents'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/support/agents', hasItems, signal),
    retry,
  });
}
