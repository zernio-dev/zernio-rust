# GetAccountHealth200ResponseTokenStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**valid** | Option<**bool**> | Whether the token is valid | [optional]
**expires_at** | Option<**String**> | When the stored access token expires. Zernio renews most tokens itself, so a near or past date alone does not mean the account must be reconnected: read `valid` and `issues`. | [optional]
**expires_in** | Option<**String**> | Human-readable time until expiry, such as `3 days`, or `Never expires`, `Auto-refreshes` (Zernio renews a short-lived token itself), `No expiry` or `Uses the parent account's token`. Absent when `valid` is false. | [optional]
**needs_refresh** | Option<**bool**> | Whether the token has expired or is close to it, within a margin that depends on the platform. It does not mean the account must be reconnected. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


