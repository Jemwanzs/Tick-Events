import type { RouteObject } from 'react-router';

import { HomePage } from '../features/home/home-page';
import { NotFoundPage } from '../shared/not-found-page';
import { Loading } from '../shared/ui/feedback';
import { ErrorPage } from './error-page';
import { Layout } from './layout';

const developerPages: RouteObject[] = __DIAGNOSTICS__
  ? [
      {
        path: 'system-status',
        lazy: async () => {
          const page = await import('../features/system-status/system-status-page');
          return { Component: page.SystemStatusPage };
        },
      },
      {
        path: 'gallery',
        lazy: async () => {
          const page = await import('../features/gallery/gallery-page');
          return { Component: page.GalleryPage };
        },
      },
    ]
  : [];

// Pages to enter an account. They load the account text with them.
const entryPages: RouteObject[] = __ACCOUNTS__
  ? [
      {
        path: 'create-account',
        lazy: async () => {
          const page = await import('../features/account/register-page');
          return { Component: page.RegisterPage };
        },
      },
      {
        path: 'sign-in',
        lazy: async () => {
          const page = await import('../features/account/sign-in-page');
          return { Component: page.SignInPage };
        },
      },
      // The published legal documents, which registration asks people to accept.
      {
        path: 'legal',
        lazy: async () => {
          const page = await import('../features/legal/legal-pages');
          return { Component: page.LegalIndexPage };
        },
      },
      {
        path: 'legal/:reference',
        lazy: async () => {
          const page = await import('../features/legal/legal-pages');
          return { Component: page.LegalDocumentPage };
        },
      },
      {
        path: 'legal/:reference/versions/:number',
        lazy: async () => {
          const page = await import('../features/legal/legal-pages');
          return { Component: page.LegalPublishedVersionPage };
        },
      },
      {
        path: 'confirm-email',
        lazy: async () => {
          const page = await import('../features/account/confirm-email-page');
          return { Component: page.ConfirmEmailPage };
        },
      },
      {
        path: 'reset-password',
        lazy: async () => {
          const page = await import('../features/account/reset-password-page');
          return { Component: page.ResetPasswordPage };
        },
      },
      {
        path: 'invitation',
        lazy: async () => {
          const page = await import('../features/workspace/invitation-page');
          return { Component: page.InvitationPage };
        },
      },
      {
        path: 'staff-invitation',
        lazy: async () => {
          const page = await import('../features/console/staff-invitation-page');
          return { Component: page.StaffInvitationPage };
        },
      },
    ]
  : [];

// The frame of a signed-in person's own pages, with their own menu in the header.
const accountFrame = {
  errorElement: <ErrorPage />,
  hydrateFallbackElement: <Loading />,
  lazy: async () => {
    const area = await import('../features/account/account-area');
    return { Component: area.AccountArea };
  },
};

const accountArea: RouteObject[] = __ACCOUNTS__
  ? [
      {
        ...accountFrame,
        // Where the link in an email leads. It works only for the person who asked for it.
        path: 'confirm-new-email',
        children: [
          {
            index: true,
            lazy: async () => {
              const page = await import('../features/account/security/confirm-new-email-page');
              return { Component: page.ConfirmNewEmailPage };
            },
          },
        ],
      },
      {
        ...accountFrame,
        path: 'account',
        children: [
          {
            index: true,
            lazy: async () => {
              const page = await import('../features/account/profile-page');
              return { Component: page.ProfilePage };
            },
          },
          {
            path: 'security',
            lazy: async () => {
              const page = await import('../features/account/security/security-page');
              return { Component: page.SecurityPage };
            },
          },
          {
            path: 'security/password',
            lazy: async () => {
              const page = await import('../features/account/security/password-page');
              return { Component: page.PasswordPage };
            },
          },
          {
            path: 'security/email',
            lazy: async () => {
              const page = await import('../features/account/security/email-page');
              return { Component: page.EmailPage };
            },
          },
          {
            path: 'security/two-step',
            lazy: async () => {
              const page = await import('../features/account/security/two-step-page');
              return { Component: page.TwoStepPage };
            },
          },
          {
            path: 'security/passkeys',
            lazy: async () => {
              const page = await import('../features/account/security/passkeys-page');
              return { Component: page.PasskeysPage };
            },
          },
          {
            path: 'activity',
            lazy: async () => {
              const page = await import('../features/account/security/activity-page');
              return { Component: page.ActivityPage };
            },
          },
          {
            path: 'support',
            lazy: async () => {
              const page = await import('../features/support/support-page');
              return { Component: page.SupportPage };
            },
          },
          {
            path: 'support/new',
            lazy: async () => {
              const page = await import('../features/support/new-case-page');
              return { Component: page.NewCasePage };
            },
          },
          {
            path: 'support/:id',
            lazy: async () => {
              const page = await import('../features/support/case-page');
              return { Component: page.CasePage };
            },
          },
          { path: '*', element: <NotFoundPage /> },
        ],
      },
      {
        ...accountFrame,
        path: 'workspaces',
        children: [
          {
            index: true,
            lazy: async () => {
              const page = await import('../features/workspace/workspaces-page');
              return { Component: page.WorkspacesPage };
            },
          },
          {
            path: 'new',
            lazy: async () => {
              const page = await import('../features/workspace/new-workspace-page');
              return { Component: page.NewWorkspacePage };
            },
          },
        ],
      },
      {
        // The platform console. To anyone who is not staff it looks like a missing page.
        path: 'console',
        errorElement: <ErrorPage />,
        hydrateFallbackElement: <Loading />,
        lazy: async () => {
          const area = await import('../features/console/console-area');
          return { Component: area.ConsoleArea };
        },
        children: [
          {
            index: true,
            lazy: async () => {
              const page = await import('../features/console/home-page');
              return { Component: page.HomePage };
            },
          },
          {
            path: 'audit',
            lazy: async () => {
              const page = await import('../features/console/audit-page');
              return { Component: page.AuditPage };
            },
          },
          {
            path: 'tenants',
            lazy: async () => {
              const page = await import('../features/console/tenants-page');
              return { Component: page.TenantsPage };
            },
          },
          {
            path: 'tenants/new',
            lazy: async () => {
              const page = await import('../features/console/tenant-create-page');
              return { Component: page.CreateTenantPage };
            },
          },
          {
            path: 'tenants/:id',
            lazy: async () => {
              const page = await import('../features/console/tenant-page');
              return { Component: page.TenantPage };
            },
          },
          {
            path: 'tenants/:id/suspend',
            lazy: async () => {
              const page = await import('../features/console/tenant-change-page');
              return { Component: page.SuspendTenantPage };
            },
          },
          {
            path: 'tenants/:id/restore',
            lazy: async () => {
              const page = await import('../features/console/tenant-change-page');
              return { Component: page.RestoreTenantPage };
            },
          },
          {
            path: 'tenants/:id/owner-invitation',
            lazy: async () => {
              const page = await import('../features/console/tenant-create-page');
              return { Component: page.InviteOwnerPage };
            },
          },
          {
            path: 'people',
            lazy: async () => {
              const page = await import('../features/console/people-page');
              return { Component: page.PeoplePage };
            },
          },
          {
            path: 'people/:id',
            lazy: async () => {
              const page = await import('../features/console/person-page');
              return { Component: page.PersonPage };
            },
          },
          {
            path: 'people/:id/restrict',
            lazy: async () => {
              const page = await import('../features/console/person-change-page');
              return { Component: page.RestrictPersonPage };
            },
          },
          {
            path: 'people/:id/restore',
            lazy: async () => {
              const page = await import('../features/console/person-change-page');
              return { Component: page.RestorePersonPage };
            },
          },
          {
            path: 'people/:id/sign-out',
            lazy: async () => {
              const page = await import('../features/console/person-change-page');
              return { Component: page.SignOutPersonPage };
            },
          },
          {
            path: 'staff',
            lazy: async () => {
              const page = await import('../features/console/staff-page');
              return { Component: page.StaffPage };
            },
          },
          {
            path: 'staff/invite',
            lazy: async () => {
              const page = await import('../features/console/invite-page');
              return { Component: page.InvitePage };
            },
          },
          {
            path: 'staff/:id',
            lazy: async () => {
              const page = await import('../features/console/member-page');
              return { Component: page.MemberPage };
            },
          },
          {
            path: 'staff/:id/roles',
            lazy: async () => {
              const page = await import('../features/console/member-change-page');
              return { Component: page.MemberRolesPage };
            },
          },
          {
            path: 'staff/:id/suspend',
            lazy: async () => {
              const page = await import('../features/console/member-change-page');
              return { Component: page.SuspendPage };
            },
          },
          {
            path: 'staff/:id/restore',
            lazy: async () => {
              const page = await import('../features/console/member-change-page');
              return { Component: page.RestorePage };
            },
          },
          {
            path: 'staff/:id/end-sessions',
            lazy: async () => {
              const page = await import('../features/console/member-change-page');
              return { Component: page.EndSessionsPage };
            },
          },
          {
            path: 'approvals',
            lazy: async () => {
              const page = await import('../features/console/approvals-page');
              return { Component: page.ApprovalsPage };
            },
          },
          {
            path: 'approvals/:id',
            lazy: async () => {
              const page = await import('../features/console/approval-page');
              return { Component: page.ApprovalPage };
            },
          },
          {
            path: 'markets',
            lazy: async () => {
              const page = await import('../features/console/markets-page');
              return { Component: page.MarketsPage };
            },
          },
          {
            path: 'markets/new',
            lazy: async () => {
              const page = await import('../features/console/market-form-page');
              return { Component: page.CreateMarketPage };
            },
          },
          {
            path: 'markets/:id',
            lazy: async () => {
              const page = await import('../features/console/market-page');
              return { Component: page.MarketPage };
            },
          },
          {
            path: 'markets/:id/edit',
            lazy: async () => {
              const page = await import('../features/console/market-form-page');
              return { Component: page.ChangeMarketPage };
            },
          },
          {
            path: 'markets/:id/state',
            lazy: async () => {
              const page = await import('../features/console/market-state-page');
              return { Component: page.MarketStatePage };
            },
          },
          {
            path: 'integrations',
            lazy: async () => {
              const page = await import('../features/console/integrations-page');
              return { Component: page.IntegrationsPage };
            },
          },
          {
            path: 'integrations/:id',
            lazy: async () => {
              const page = await import('../features/console/integration-page');
              return { Component: page.IntegrationPage };
            },
          },
          {
            path: 'discounts',
            lazy: async () => {
              const page = await import('../features/console/discounts-page');
              return { Component: page.DiscountsPage };
            },
          },
          {
            path: 'discounts/:id',
            lazy: async () => {
              const page = await import('../features/console/discount-page');
              return { Component: page.DiscountPage };
            },
          },
          {
            path: 'legal',
            lazy: async () => {
              const page = await import('../features/console/legal-page');
              return { Component: page.LegalPage };
            },
          },
          {
            path: 'legal/new',
            lazy: async () => {
              const page = await import('../features/console/legal-draft-page');
              return { Component: page.LegalNewPage };
            },
          },
          {
            path: 'legal/:id',
            lazy: async () => {
              const page = await import('../features/console/legal-document-page');
              return { Component: page.LegalDocumentPage };
            },
          },
          {
            path: 'legal/:id/versions/:version',
            lazy: async () => {
              const page = await import('../features/console/legal-version-page');
              return { Component: page.LegalVersionPage };
            },
          },
          {
            path: 'legal/:id/versions/:version/edit',
            lazy: async () => {
              const page = await import('../features/console/legal-draft-page');
              return { Component: page.LegalDraftPage };
            },
          },
          {
            path: 'verification',
            lazy: async () => {
              const page = await import('../features/console/verification-page');
              return { Component: page.VerificationPage };
            },
          },
          {
            path: 'verification/cases/:id',
            lazy: async () => {
              const page = await import('../features/console/verification-case-page');
              return { Component: page.VerificationCasePage };
            },
          },
          {
            path: 'support',
            lazy: async () => {
              const page = await import('../features/console/support-page');
              return { Component: page.SupportPage };
            },
          },
          {
            path: 'support/:id',
            lazy: async () => {
              const page = await import('../features/console/support-case-page');
              return { Component: page.SupportCasePage };
            },
          },
          {
            path: 'features',
            lazy: async () => {
              const page = await import('../features/console/features-page');
              return { Component: page.FeaturesPage };
            },
          },
          {
            path: 'features/:id',
            lazy: async () => {
              const page = await import('../features/console/feature-page');
              return { Component: page.FeaturePage };
            },
          },
          {
            path: 'plans',
            lazy: async () => {
              const page = await import('../features/console/plans-page');
              return { Component: page.PlansPage };
            },
          },
          {
            path: 'plans/:id',
            lazy: async () => {
              const page = await import('../features/console/plan-page');
              return { Component: page.PlanPage };
            },
          },
          {
            path: 'plans/:id/versions/:version',
            lazy: async () => {
              const page = await import('../features/console/plan-version-page');
              return { Component: page.PlanVersionPage };
            },
          },
          {
            path: 'plans/:id/versions/:version/edit',
            lazy: async () => {
              const page = await import('../features/console/plan-draft-page');
              return { Component: page.PlanDraftPage };
            },
          },
          {
            path: 'subscriptions',
            lazy: async () => {
              const page = await import('../features/console/subscriptions-page');
              return { Component: page.SubscriptionsPage };
            },
          },
          {
            path: 'subscriptions/:tenant',
            lazy: async () => {
              const page = await import('../features/console/workspace-plan-page');
              return { Component: page.WorkspacePlanPage };
            },
          },
          {
            path: 'currencies',
            lazy: async () => {
              const page = await import('../features/console/currencies-page');
              return { Component: page.CurrenciesPage };
            },
          },
          {
            path: 'languages',
            lazy: async () => {
              const page = await import('../features/console/languages-page');
              return { Component: page.LanguagesPage };
            },
          },
          {
            path: 'settings',
            lazy: async () => {
              const page = await import('../features/console/settings-page');
              return { Component: page.SettingsPage };
            },
          },
          {
            path: 'settings/:key',
            lazy: async () => {
              const page = await import('../features/console/setting-page');
              return { Component: page.SettingPage };
            },
          },
          { path: '*', element: <NotFoundPage /> },
        ],
      },
      {
        // The address names the workspace, so that several can be open in several tabs.
        path: 'workspaces/:workspaceId',
        errorElement: <ErrorPage />,
        hydrateFallbackElement: <Loading />,
        lazy: async () => {
          const area = await import('../features/workspace/workspace-area');
          return { Component: area.WorkspaceArea };
        },
        children: [
          {
            index: true,
            lazy: async () => {
              const page = await import('../features/workspace/overview-page');
              return { Component: page.OverviewPage };
            },
          },
          {
            path: 'people',
            lazy: async () => {
              const page = await import('../features/workspace/people-page');
              return { Component: page.PeoplePage };
            },
          },
          {
            path: 'people/:membershipId',
            lazy: async () => {
              const page = await import('../features/workspace/member-page');
              return { Component: page.MemberPage };
            },
          },
          {
            path: 'security',
            lazy: async () => {
              const page = await import('../features/workspace/security-page');
              return { Component: page.SecurityPage };
            },
          },
          {
            path: 'history',
            lazy: async () => {
              const page = await import('../features/workspace/history-page');
              return { Component: page.HistoryPage };
            },
          },
          {
            path: 'settings',
            lazy: async () => {
              const page = await import('../features/workspace/settings-page');
              return { Component: page.SettingsPage };
            },
          },
          {
            path: 'roles',
            lazy: async () => {
              const page = await import('../features/workspace/roles-page');
              return { Component: page.RolesPage };
            },
          },
          {
            path: 'roles/new',
            lazy: async () => {
              const page = await import('../features/workspace/role-page');
              return { Component: page.NewRolePage };
            },
          },
          {
            path: 'roles/:roleId',
            lazy: async () => {
              const page = await import('../features/workspace/role-page');
              return { Component: page.RolePage };
            },
          },
          {
            path: 'invitations',
            lazy: async () => {
              const page = await import('../features/workspace/invitations-page');
              return { Component: page.InvitationsPage };
            },
          },
          {
            path: 'invitations/new',
            lazy: async () => {
              const page = await import('../features/workspace/invite-page');
              return { Component: page.InvitePage };
            },
          },
        ],
      },
    ]
  : [];

// Developer previews of the layouts, outside the public frame. Not in normal builds.
const layoutPreviews: RouteObject[] = __DIAGNOSTICS__
  ? (
      [
        ['preview/public/:section?', 'PublicPreview'],
        ['preview/workspace/:section?', 'WorkspacePreview'],
        ['preview/console/:section?', 'ConsolePreview'],
        ['preview/attendee/:section?', 'AttendeePreview'],
        ['preview/scanner', 'ScannerPreview'],
      ] as const
    ).map(([path, name]) => ({
      path,
      errorElement: <ErrorPage />,
      hydrateFallbackElement: <Loading />,
      lazy: async () => {
        const previews = await import('../features/gallery/layout-previews');
        return { Component: previews[name] };
      },
    }))
  : [];

export const routes: RouteObject[] = [
  {
    element: <Layout />,
    errorElement: <ErrorPage />,
    hydrateFallbackElement: <Loading />,
    children: [
      {
        // Keeps the header and footer when a single page fails.
        errorElement: <ErrorPage />,
        children: [
          { index: true, element: <HomePage /> },
          ...entryPages,
          ...developerPages,
          { path: '*', element: <NotFoundPage /> },
        ],
      },
    ],
  },
  // More specific than the catch-all above, so they match first wherever they are listed.
  ...accountArea,
  ...layoutPreviews,
];
