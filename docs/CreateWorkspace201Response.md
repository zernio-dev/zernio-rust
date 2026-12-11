# CreateWorkspace201Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**workspace** | Option<[**models::WorkspaceWithBilling**](WorkspaceWithBilling.md)> |  | [optional]
**api_key** | Option<[**models::ApiKey**](ApiKey.md)> | The key requested with `apiKey`. Null when the workspace was created but the key was not; `apiKeyError` then says so. | [optional]
**api_key_error** | Option<[**models::CreateWorkspace201ResponseApiKeyError**](CreateWorkspace201ResponseApiKeyError.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


