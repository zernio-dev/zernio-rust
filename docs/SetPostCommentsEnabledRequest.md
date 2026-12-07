# SetPostCommentsEnabledRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | **String** | Must be `instagram`. Any other value answers 400 `platform_not_supported`. | 
**account_id** | Option<**String**> | Which Instagram account's copy to change when the post was published to several Instagram accounts. Required in that case. | [optional]
**enabled** | **bool** | true turns comments on, false turns them off. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


