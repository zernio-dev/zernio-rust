# DeleteAccount200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | Option<**String**> |  | [optional]
**purged** | Option<**bool**> | Present with purge=true: whether the account and its data were deleted. False only when the account was reconnected before the delete. | [optional]
**grace_period_ends_at** | Option<**String**> | When the account is deleted for good unless reconnected. Absent with purge=true. | [optional]
**warning** | Option<[**models::DeleteAccount200ResponseWarning**](DeleteAccount200ResponseWarning.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


