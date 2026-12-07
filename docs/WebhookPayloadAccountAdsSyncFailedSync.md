# WebhookPayloadAccountAdsSyncFailedSync

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**last_successful_sync_at** | **String** |  | 
**failure_count** | **i32** | Consecutive failed sync attempts on the ad account's ads. | 
**error_category** | **ErrorCategory** | Why the ad account stopped syncing. New values may be added.  - `ad_account_not_listed`: the platform no longer returns the ad account to this connection (access removed, or a platform-side change). - `ad_account_inactive`: the platform still returns the ad account but reports it disabled, closed or restricted. Resolve it with the platform; a reconnect does not help. - `sync_error`: the platform returned an error, see `error`. - `stale`: no sync succeeded and no error was recorded.  (enum: ad_account_not_listed, ad_account_inactive, sync_error, stale) | 
**error** | **String** | Human-readable detail, for display and debugging. Branch on errorCategory. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


