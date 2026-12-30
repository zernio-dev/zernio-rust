# ManagedAdAccount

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
**account_id** | Option<**String**> | The ads account id to use with the other ads endpoints. Null until the account is open. | 
**platform** | **Platform** |  (enum: metaads, googleads) | 
**platform_ad_account_id** | Option<**String**> | The ad account id on the network. Null until it is created. | 
**status** | [**models::ManagedAdAccountStatus**](ManagedAdAccountStatus.md) |  | 
**monthly_cap_cents** | Option<**i32**> | Your own monthly spend cap on the account, in USD cents. Null when none. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


