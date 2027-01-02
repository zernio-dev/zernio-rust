# GetAdBudget200ResponseAdBudgetAccountsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | **State** | `requested` while it opens (see `waitingFor`), `open` once ads can run, `failed` when it could not be opened, `paused` while you paused it, `suspended` while the network disabled it, `settling` from a close until its final charge, `closed` after. (enum: requested, open, failed, paused, suspended, settling, closed) | 
**waiting_for** | Option<**WaitingFor**> | While `requested`: `enrollment` (the workspace's application is not approved yet), `funding` (add the amount in `message` to open the saved request), `capacity` (queued, nothing needed now) or `provisioning` (being created, usually minutes). Null otherwise.  Without enough balance, `capacity` can change to `funding` when its turn comes. (enum: enrollment, capacity, provisioning, funding, ) | 
**reason** | **String** | The sentence to show. Null while open with nothing to say. | 
**message** | **String** | Same as `reason`. | 
**taking_longer** | **bool** | True when opening takes longer than usual; `message` says so. | 
**platform_status** | **String** | The network's own status of the account (for example `active`, `disabled`, `unsettled`). Null before the first check. | 
**settles_at** | **String** | When the final charge of a settling account runs. | 
**closes_unused_at** | **String** | When Zernio closes the account for having no campaigns and no spend. Null unless you were warned. | 
**can_keep** | **bool** | Whether `POST /v1/ads/accounts/{accountId}/keep` works now: only while warned, once per account. | 
**can_pause** | **bool** | Whether `POST /v1/ads/accounts/{accountId}/pause` works now. | 
**can_resume** | **bool** | Whether `POST /v1/ads/accounts/{accountId}/resume` works now. | 
**id** | **String** | The ad account by Zernio's id (`managedAdAccountId`). | 
**enrollment_id** | Option<**String**> | The business (application) the account was opened for. | [optional]
**account_id** | Option<**String**> | The ads account id to use with the other ads endpoints. Null until the account is open, and once it is closed. | 
**profile_id** | Option<**String**> |  | 
**platform** | **Platform** |  (enum: metaads, googleads) | 
**name** | **String** |  | 
**currency** | **String** | Account billing currency (`USD`, `EUR`, or `GBP`). | 
**platform_ad_account_id** | Option<**String**> |  | 
**status** | [**models::ManagedAdAccountStatus**](ManagedAdAccountStatus.md) |  | 
**replacement_status** | Option<**ReplacementStatus**> | Progress of an automatic replacement for this account, when one was started. (enum: opening, migrating, cloning, live, blocked, failed, ) | [optional]
**pause** | [**models::GetAdBudget200ResponseAdBudgetAccountsInnerAllOfPause**](GetAdBudget200ResponseAdBudgetAccountsInnerAllOfPause.md) |  | 
**monthly_cap_cents** | Option<**i32**> | Your own monthly cap on the account, in USD cents. Null when none. | 
**spend_month_cents** | **i32** | The account's media spend charged this calendar month (UTC), in USD cents. | 
**native_spend_month_cents** | Option<**i32**> | Non-USD accounts only: media spend charged this calendar month in the account's native currency cents. | [optional]
**resumed_at** | Option<**String**> | When Zernio last switched the account's campaigns back on after a pause. | 
**daily_budget_limit** | Option<[**models::GetAdBudget200ResponseAdBudgetAccountsInnerAllOfDailyBudgetLimit**](GetAdBudget200ResponseAdBudgetAccountsInnerAllOfDailyBudgetLimit.md)> |  | [optional]
**created_at** | **String** | When the account was asked for. | 
**opened_at** | Option<**String**> | When the ad network opened the account. Null until then. | [optional]
**conversions** | Option<[**models::ManagedConversions**](ManagedConversions.md)> |  | 
**transition** | Option<**Transition**> | Zernio is switching the account back on (`switching_on`: paused for the balance, now above `resumesAboveCents`) or off (`switching_off`: while its pause call runs). Set until the network confirms, a minute at most; read the budget again until it is null. (enum: switching_on, switching_off, ) | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


