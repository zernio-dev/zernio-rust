# \UsageApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_ads_addon_access**](UsageApi.md#get_ads_addon_access) | **GET** /v1/user/ads-access | Check ads access
[**get_analytics_addon_access**](UsageApi.md#get_analytics_addon_access) | **GET** /v1/user/analytics-access | Check Analytics add-on access
[**get_billing**](UsageApi.md#get_billing) | **GET** /v1/billing | Account billing snapshot (plan, cycle, balance, caps, status)
[**get_billing_details**](UsageApi.md#get_billing_details) | **GET** /v1/billing/details | Get billing details
[**get_calls_usage**](UsageApi.md#get_calls_usage) | **GET** /v1/usage/calls | Calling usage and cost
[**get_inbox_addon_access**](UsageApi.md#get_inbox_addon_access) | **GET** /v1/user/inbox-access | Check Inbox add-on access
[**get_sms_usage**](UsageApi.md#get_sms_usage) | **GET** /v1/usage/sms | SMS usage (volumes)
[**get_usage**](UsageApi.md#get_usage) | **GET** /v1/usage | Usage snapshot (default) or billed-spend metering (with params)
[**get_usage_stats**](UsageApi.md#get_usage_stats) | **GET** /v1/usage-stats | Get plan and usage snapshot (plan, limits, payment status)
[**get_x_api_pricing**](UsageApi.md#get_x_api_pricing) | **GET** /v1/billing/x-pricing | Get X API pricing table
[**update_auto_upgrade**](UsageApi.md#update_auto_upgrade) | **PATCH** /v1/user/auto-upgrade | Turn plan auto-upgrade on or off
[**update_billing_details**](UsageApi.md#update_billing_details) | **PATCH** /v1/billing/details | Update billing details



## get_ads_addon_access

> models::GetAdsAddonAccess200Response get_ads_addon_access()
Check ads access

Whether the caller can use the Ads endpoints (boosts, campaigns and ad accounts), and, on a legacy plan without ads, what ads would cost on that plan.  A teammate inherits access from the team or workspace that pays (`inheritedFromRootUser`). 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAdsAddonAccess200Response**](getAdsAddonAccess_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_analytics_addon_access

> models::GetAnalyticsAddonAccess200Response get_analytics_addon_access()
Check Analytics add-on access

Whether the caller can use the Analytics endpoints, and what the analytics add-on would cost on their plan.  A teammate inherits access from the team or workspace that pays (`inheritedFromRootUser`). 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetAnalyticsAddonAccess200Response**](getAnalyticsAddonAccess_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_billing

> models::BillingSnapshot get_billing()
Account billing snapshot (plan, cycle, balance, caps, status)

The billing \"wallet/statement\" view: current plan, billing cycle, accrued balance + remaining credits this period, spend caps, and payment / access status. This is the billing half of the legacy `/v1/usage-stats` snapshot. The per-product consumption half is metering and lives on `GET /v1/usage`.  Accounts on usage-based billing get a populated `balance`; legacy Stripe accounts get `balance: null` plus a deprecated `legacy.limits` block and, when payment-blocked, `status.openInvoiceUrl` / `status.declineReason`. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::BillingSnapshot**](BillingSnapshot.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_billing_details

> models::BillingDetails get_billing_details()
Get billing details

The name, address and tax ids your invoices are issued to: the billing owner's details, as Billing > Billing details shows them. Top-ups over EUR 400 need a name and street address here (`billing_address_required` on `POST /v1/balance/top-ups`).  - 400: billing has no customer yet (add a payment method first). - 403: a profile-scoped key or a connect token, or a role in the workspace that cannot see its billing. - 409 `plan_managed_manually`: the plan is managed by the Zernio team; contact support.  Needs a full-access key or a signed-in session. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::BillingDetails**](BillingDetails.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_calls_usage

> models::GetCallsUsage200Response get_calls_usage(since, until, channel, number, group_by, profile_id, external_id)
Calling usage and cost

Aggregated calling usage across your numbers, both channels (WhatsApp Business Calling + regular phone/PSTN): call counts, answered counts, minutes, and cost. Use it for cost visibility or to rebill your own customers per number.  Costs come from each call's billing snapshot, so this endpoint always agrees with the invoice: `billableUSD` is what Zernio bills; `metaUSD` is the WhatsApp per-minute charge Meta bills directly to your WABA (display only, never billed by Zernio).  Optional `groupBy` returns a breakdown by UTC day, by your number, by channel, or by profile. Defaults to the last 30 days.  ### Per profile  A call belongs to the profile of the account (number) it was placed on.  - `profileId` or `externalId` scopes every figure to one profile. - `groupBy=profile` returns one group per profile carrying its `profileId` and `externalId`. - Calls on numbers outside any of your profiles count in `totals` but in no group. - A profile-scoped API key or member only ever sees its own profiles' calls, with or without a filter (since 1.630.0), so `totals` and every group cover those profiles only. Full-access keys and sessions see the whole team. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**since** | Option<**String**> | Start of the window (inclusive). Default 30 days before `until`. |  |
**until** | Option<**String**> | End of the window (exclusive). Default now. |  |
**channel** | Option<**String**> |  |  |
**number** | Option<**String**> | Scope to calls involving this number (typically one of YOUR numbers). E.164, leading + optional. |  |
**group_by** | Option<**String**> |  |  |
**profile_id** | Option<**String**> | Scope to the calls of this profile. Mutually exclusive with `externalId`. 404 when the profile is not in your team or outside a scoped key's profiles. |  |
**external_id** | Option<**String**> | Same as `profileId`, naming the profile by the `externalId` you set on it. 404 when none of your visible profiles carries it; 400 when two of them do. |  |

### Return type

[**models::GetCallsUsage200Response**](getCallsUsage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_inbox_addon_access

> models::GetInboxAddonAccess200Response get_inbox_addon_access()
Check Inbox add-on access

Whether the caller can use the Inbox (comments, DMs and reviews), and what the inbox add-on would cost on their plan.  A teammate inherits access from the team or workspace that pays (`inheritedFromRootUser`). On current plans the Inbox is included; the add-on is needed only on legacy plans. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetInboxAddonAccess200Response**](getInboxAddonAccess_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_sms_usage

> models::GetSmsUsage200Response get_sms_usage(since, until, number, group_by, profile_id, external_id)
SMS usage (volumes)

Aggregated SMS/MMS volumes across your numbers: sent, received, and total message counts, with an optional breakdown by UTC day or by number. Defaults to the last 30 days.  Volumes only, deliberately: SMS cost is carrier-rated asynchronously and billed to your invoice, so per-message cost is not available here. Calling usage (GET /v1/usage/calls) does include billable cost.  ### Per profile  A message belongs to the profile of the SMS number it went through.  - `profileId` or `externalId` scopes the counts to one profile. Combined with `number`, only that number's messages on that profile count. - `groupBy=profile` returns one group per profile carrying its `profileId` and `externalId`. - Alphanumeric sender IDs sit on no profile, so their messages count in `totals` but in no group. - A profile-scoped API key or member only ever sees its own profiles' messages, with or without a filter (since 1.630.0). Full-access keys and sessions see every number. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**since** | Option<**String**> | Start of the window (inclusive). Default 30 days before `until`. |  |
**until** | Option<**String**> | End of the window (exclusive). Default now. |  |
**number** | Option<**String**> | Scope to one of YOUR SMS-enabled numbers (E.164, leading + optional). |  |
**group_by** | Option<**String**> |  |  |
**profile_id** | Option<**String**> | Scope to the messages of this profile. Mutually exclusive with `externalId`. 404 when the profile is not in your team or outside a scoped key's profiles. |  |
**external_id** | Option<**String**> | Same as `profileId`, naming the profile by the `externalId` you set on it. 404 when none of your visible profiles carries it; 400 when two of them do. |  |

### Return type

[**models::GetSmsUsage200Response**](getSmsUsage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_usage

> models::GetUsage200Response get_usage(reconcile, range, from, to, granularity, group_by, profile_id, external_id, account_id)
Usage snapshot (default) or billed-spend metering (with params)

Dual-mode endpoint, selected by query params, and fully backward compatible.  ### Without metering params (the default)  Returns the plan / quota / usage snapshot: plan name, billing period, limits, usage counts, access state. Identical to `GET /v1/usage-stats`. Existing integrations keep working unchanged.  ### With `range`, `granularity`, `from`, or `to`  Returns usage METERING: billed spend (USD) by product family over the window, at `day` / `month` / `total` granularity. Product families: `accounts`, `numbers`, `imessage`, `rcs`, `calls`, `sms`, `messages`, `verify`, `dlc`, `xApi`, `ads`, `automations`, `websiteEvents`, `credits`, `other`.  Data comes from the usage-based invoice breakdown (the CHARGE view, which always reconciles with what gets billed). Also served at `GET /v1/usage/daily`.  Usage-based accounts only: legacy Stripe accounts get `{ \"supported\": false, \"days\": [] }`.  ### Attribution (metering mode)  `groupBy=profile|account` adds an `attribution` breakdown of the window's spend per profile or account. It is assembled from your own records and pro-rated against the invoice so `sum(groups) + unattributed` equals `totals` exactly.  `profileId` / `accountId` instead project the whole payload (`days`, `totals`, `lineItems`) onto that one group:  - `peaks`, `callUsage` and `tax` are then `null` (team-level facts). - Projected `days` spread the group's period share over each day (usage is attributed per period, not per day). - `profileId` / `accountId` on their own do not select metering mode: pair them with `range`. - `externalId` names the profile by the id you set on it (`POST /v1/profiles`), so you can bill a tenant without storing our profile id.  With `groupBy=profile`, each group also carries `profileId` and `externalId`.  Profile-scoped API keys and members only see their profiles' groups (`attribution.restricted: true`, with `totals` summing the visible groups).  Credits, managed messages, RCS messages, ad automations, Verify and website events are always unattributed.  iMessage sender and RCS agent fees go to the profile of the sender or agent. Automation runs split each day's fee by that day's runs.  A 10DLC fee goes to a profile only when its registration names one. Registrations filed by API or dashboard belong to the owner and stay unattributed.  A caller that sees the whole workspace gets `restricted: false` and the same `totals` as without `groupBy`.  Since 1.822.0, shares are measured over what the workspace's bill carries (before, over everything its members held in any workspace):  - Its own profiles count, whoever connected their accounts. What its members hold on other bills takes no share. - A profile moved between workspaces counts on each bill for the days it was there. - What the bill carried for a profile that moved out, or still carries from outside the workspace, is `unattributed` and never named.  Since 1.817.0 every billed account has one even price: the window's `accounts` total, after tiers and the monthly credit, divided by the accounts connected now (since 1.822.0, the ones the bill carries). Before, the oldest accounts took the credit and could show $0. Your invoice did not change.  Example: 5 accounts cost $30 minus the $12 credit, $18, so $3.60 each. A profile with 2 of them shows $7.20. In a contract's first month, a credit carried over is unattributed instead, so they show $6.00 each.  Since 1.630.0 a profile-scoped key or member never gets the team payload in metering mode: without `groupBy` or a filter, `days`, `totals` and `lineItems` are projected onto its visible profiles, `peaks`, `callUsage` and `tax` are `null`, and no `attribution` is returned. Full-access keys and sessions keep the team payload.  ### Related endpoints  - Per-domain consumption *volumes*: `GET /v1/usage/calls` and `GET /v1/usage/sms`. - The billing statement (balance, credits, caps, payment status): `GET /v1/billing`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**reconcile** | Option<**bool**> | Snapshot mode only. For Stripe subscription users, `true` forces a subscription reconciliation pass even when cached plan data looks complete.  |  |
**range** | Option<**String**> | Window to report. `cycle` / `prev-cycle` resolve to the customer's real billing-period bounds (falling back to a trailing 30 days when no invoice exists yet); `7d`…`12mo` are trailing windows; `custom` uses `from` / `to`.  |  |[default to cycle]
**from** | Option<**String**> | Inclusive start (UTC date). Required when `range=custom`. |  |
**to** | Option<**String**> | Inclusive end (UTC date). Required when `range=custom`. Max span 366 days. |  |
**granularity** | Option<**String**> | Bucketing of the `days` series: `day` (one row per UTC day), `month` (one row per calendar month, dated to the 1st), or `total` (no series, read `totals`). Does not affect `totals`.  |  |[default to day]
**group_by** | Option<**String**> | Metering mode. Adds `attribution`: the window's spend split per profile or per account (keys are ids; resolve names via `GET /v1/profiles` / `GET /v1/accounts`). |  |
**profile_id** | Option<**String**> | Metering mode (pair with `range`). Project the payload onto this profile's attributed share. Mutually exclusive with `externalId` and `accountId`, and `groupBy` (if given) must be `profile`; 404 when the profile is not in your team (or outside a scoped key's profiles). |  |
**external_id** | Option<**String**> | Metering mode (pair with `range`). Same as `profileId`, naming the profile by the `externalId` you set on it. Ignored without metering params. 404 when none of your visible profiles carries it; 400 when two of them do (externalId is unique per user, not per team), then filter by `profileId`. |  |
**account_id** | Option<**String**> | Metering mode (pair with `range`). Project the payload onto this account's attributed share. Mutually exclusive with `profileId` and `externalId`, and `groupBy` (if given) must be `account`; 404 when the account is not visible to the caller. |  |

### Return type

[**models::GetUsage200Response**](getUsage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_usage_stats

> models::UsageStats get_usage_stats(reconcile, profile_id, external_id)
Get plan and usage snapshot (plan, limits, payment status)

The plan / quota / payment-status snapshot: current plan name, billing period, plan limits, usage counts, and access state.  Identical to a bare `GET /v1/usage` call (this path is its deprecated alias).  ### Related endpoints  - Billed spend by product: call `GET /v1/usage` with `range` / `granularity` params. - Billed spend per profile, by your own `externalId`: `GET /v1/usage?range=cycle&groupBy=profile` ([what each customer costs you](/multi-tenant)). - The statement view (balance, credits, caps, payment status) lives at `GET /v1/billing`.  ### Response shape  The response shape depends on the account's `billingSystem`:  - Stripe users: per-period `usage.uploads` / `usage.profiles` counters. - Usage-based billing users: `usage.connectedAccounts`, `usage.xApiCallsByOperation` (per-operation X API call counts; resolve keys via `GET /v1/billing/x-pricing`), plus a `spend` block with `currentPeriodCents`, `xSpendCents`, and `xSpendLimitCents`.  The legacy `usage.xApiCalls` 3-tier aggregate is still emitted for back-compat. It excludes the $0.200 URL tier and any future tiers, so new clients should consume `xApiCallsByOperation` only.  ### Per profile  `profileId` or `externalId` adds a `profile` block with the counters that are meaningful per profile (`usage.connectedAccounts`). Everything else (plan, limits, uploads, X usage, spend, payment state) stays team-level. These filters work on this path only: a bare `GET /v1/usage` ignores them.  Since 1.630.0 a profile-scoped API key or member gets a `profiles` array with one block per profile it can see (or the single `profile` block when it filters), and `usage.connectedAccounts` / `usage.profiles` count only those profiles.  Plan, billing and payment fields are unchanged. Full-access keys and sessions keep the team counts and get no `profiles` array. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**reconcile** | Option<**bool**> | For Stripe subscription users, `true` forces a subscription reconciliation pass even when cached plan data looks complete. Omit the parameter, or pass `false`, to use the default first-time-only reconciliation behavior. Invalid boolean values are rejected.  |  |
**profile_id** | Option<**String**> | Add the `profile` block for this profile. Mutually exclusive with `externalId`. 404 when the profile is not in your team or outside a scoped key's profiles. |  |
**external_id** | Option<**String**> | Same as `profileId`, naming the profile by the `externalId` you set on it. 404 when none of your visible profiles carries it; 400 when two of them do. |  |

### Return type

[**models::UsageStats**](UsageStats.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_x_api_pricing

> models::XApiPricing get_x_api_pricing()
Get X API pricing table

Returns Zernio's canonical X API pricing table. Each X action has its own billing product and its own rate, and Zernio passes X API costs through at exact rates with zero markup.  The response is identical for every authenticated user (pricing is universal), so it is safe to cache on the client for the duration of a billing period.  To compute your own per-operation spend, pair this endpoint with `GET /v1/usage-stats`, which returns `usage.xApiCallsByOperation` keyed by the same `operation` field you get here. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::XApiPricing**](XApiPricing.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_auto_upgrade

> models::UpdateAutoUpgrade200Response update_auto_upgrade(update_auto_upgrade_request)
Turn plan auto-upgrade on or off

When on, a legacy paid plan moves to the next tier instead of refusing a post or account over its limit. Set on the account that pays: a billing admin changes the owner's setting.  Only the owner or a billing admin may call this, with a full-access API key: a restricted (`zrk_`) key gets 403. Not available on the Free or Unlimited plans or to AppSumo users (403 `feature_not_available`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_auto_upgrade_request** | [**UpdateAutoUpgradeRequest**](UpdateAutoUpgradeRequest.md) |  | [required] |

### Return type

[**models::UpdateAutoUpgrade200Response**](updateAutoUpgrade_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_billing_details

> models::BillingDetails update_billing_details(update_billing_details_request)
Update billing details

Sets the name, address and tax id your invoices are issued to. Omitted fields keep their value; send at least one. Answers the details as saved.  An address is checked with Stripe Tax when it is saved, so one that gives no tax location is refused here instead of on a later invoice.  An address with only `country` (and `postal_code`) clears the street fields. A valid address also lifts a suspension that was only for an invalid billing address.  `taxId` replaces the tax id on file (one at a time); `null` removes it. An EU VAT number is then checked with VIES by Stripe (`verification` on `GET /v1/billing/details`); one VIES confirms makes top-ups reverse charged.  - 400 `invalid_billing_address`: the address gives no tax location. Check the postal code, state and country. Nothing was changed. - 400 `invalid_tax_id`: the tax id is not valid for its type. The address and name, when sent, are already saved. - 400: an empty body, a field out of range or an unsupported `taxId.type`; or billing has no customer yet. - 403: a profile-scoped key, a connect token, or a role that cannot manage the workspace's billing. - 409 `plan_managed_manually`: the plan is managed by the Zernio team; contact support.  Needs an owner, admin or billing admin, signed in or through a full-access key they created. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_billing_details_request** | [**UpdateBillingDetailsRequest**](UpdateBillingDetailsRequest.md) |  | [required] |

### Return type

[**models::BillingDetails**](BillingDetails.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

