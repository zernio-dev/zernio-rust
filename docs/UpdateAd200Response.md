# UpdateAd200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**validate_only** | Option<**bool**> | Present and true when the request was sent with validateOnly: nothing was changed. The other fields of a real update are then absent. | [optional]
**results** | Option<[**Vec<models::AdWriteValidationResult>**](AdWriteValidationResult.md)> | validateOnly only: one entry, the object Meta validated. | [optional]
**ad** | Option<[**models::SingleAdWithIssues**](SingleAdWithIssues.md)> |  | [optional]
**message** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


