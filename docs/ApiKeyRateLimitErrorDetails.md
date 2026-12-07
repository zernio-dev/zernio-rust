# ApiKeyRateLimitErrorDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**current_count** | **i32** | Requests counted in the current window. | 
**limit** | **i32** | Requests allowed in the window. | 
**retry_after_seconds** | **i32** | The same value as `Retry-After`. | 
**scope** | Option<**String**> | The route limit that was reached, when it is tighter than the key limit. | [optional]
**window** | Option<**String**> | That route limit's window, for example `1 m`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


