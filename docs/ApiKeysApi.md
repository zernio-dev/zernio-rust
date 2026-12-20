# \ApiKeysApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_api_key**](ApiKeysApi.md#create_api_key) | **POST** /v1/api-keys | Create key
[**delete_api_key**](ApiKeysApi.md#delete_api_key) | **DELETE** /v1/api-keys/{keyId} | Delete key
[**list_api_keys**](ApiKeysApi.md#list_api_keys) | **GET** /v1/api-keys | List keys
[**verify_credential**](ApiKeysApi.md#verify_credential) | **GET** /v1/auth/verify | Verify credential



## create_api_key

> models::CreateApiKey201Response create_api_key(create_api_key_request)
Create key

Creates a new API key with an optional expiry. The full key value is only returned once in the response.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_api_key_request** | [**CreateApiKeyRequest**](CreateApiKeyRequest.md) |  | [required] |

### Return type

[**models::CreateApiKey201Response**](createApiKey_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_api_key

> models::DeleteApiKey200Response delete_api_key(key_id, revoke_only)
Delete key

Permanently deletes an API key (active or already revoked). Deleting an active key revokes it immediately before removing it. Pass `revokeOnly=true` to revoke an active key while keeping its revocation record.  The team owner can delete any team member's key; a non-owner member can only delete their own. Keys outside the caller's team return 404. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**key_id** | **String** |  | [required] |
**revoke_only** | Option<**bool**> | When true, revokes an active key and keeps its revocation record instead of deleting the key permanently. |  |[default to false]

### Return type

[**models::DeleteApiKey200Response**](deleteApiKey_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_api_keys

> models::ListApiKeys200Response list_api_keys(status, include_revoked)
List keys

Returns API keys with a preview only, not the full key value. By default revoked keys are omitted; pass `includeRevoked=true`, `status=revoked`, or `status=all` to include them.  For a regular team member this is their own keys; for the team owner this is every team member's keys, each carrying a `createdBy` field. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**status** | Option<**String**> | Filter keys by status. When omitted, returns all non-revoked keys unless includeRevoked is true. Takes precedence over includeRevoked. |  |
**include_revoked** | Option<**bool**> | When true, includes revoked keys alongside active keys. Ignored when status is set. |  |[default to false]

### Return type

[**models::ListApiKeys200Response**](listApiKeys_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verify_credential

> models::VerifyCredential200Response verify_credential()
Verify credential

Checks whether the bearer credential on this request is valid, without reading any data. Accepts an API key or an OAuth access token.  Intended for clients that must validate a credential before use (for example an MCP server verifying an incoming token), so they do not have to call a data endpoint to do it. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::VerifyCredential200Response**](verifyCredential_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

