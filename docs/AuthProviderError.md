# AuthProviderError

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | **String** | The most specific code: the first AADSTS code for Microsoft (for example AADSTS53003, blocked by Conditional Access), otherwise the OAuth error. | 
**error** | **String** | The OAuth error, such as invalid_grant or interaction_required. | 
**message** | Option<**String**> | The provider's error description, whitespace collapsed and cut to 500 characters. Microsoft's includes its trace and correlation IDs. | 
**error_codes** | Option<**Vec<i32>**> | Microsoft only: every AADSTS code in the answer, as numbers. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


