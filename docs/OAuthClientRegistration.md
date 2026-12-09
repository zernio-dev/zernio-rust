# OAuthClientRegistration

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_id** | **String** | Starts with late_cid_. | 
**client_name** | **String** |  | 
**client_secret** | **String** | Shown once. Enforced at the token and revocation endpoints when token_endpoint_auth_method is client_secret_post or client_secret_basic. For a public client (none) it is returned for compatibility and never checked: do not rely on it. | 
**client_id_issued_at** | **i32** | Unix seconds. | 
**client_secret_expires_at** | **i32** | 0 (never expires). | 
**redirect_uris** | **Vec<String>** |  | 
**grant_types** | **Vec<GrantTypes>** |  (enum: authorization_code, refresh_token) | 
**response_types** | **Vec<ResponseTypes>** |  (enum: code) | 
**token_endpoint_auth_method** | **TokenEndpointAuthMethod** |  (enum: none, client_secret_post, client_secret_basic) | 
**scope** | **String** | Space-separated scopes the client may request. | 
**logo_uri** | Option<**String**> | Present when the logo was kept (see the request field). | [optional]
**registration_access_token** | Option<**String**> | Shown once. Authenticates DELETE on registration_client_uri (RFC 7592). Absent on a shared client. | [optional]
**registration_client_uri** | Option<**String**> | https://zernio.com/api/oauth/register/{client_id}. Absent on a shared client. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


