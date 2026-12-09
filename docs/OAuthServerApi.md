# \OAuthServerApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**delete_o_auth_client**](OAuthServerApi.md#delete_o_auth_client) | **DELETE** /oauth/register/{clientId} | Delete an OAuth client
[**exchange_o_auth_token**](OAuthServerApi.md#exchange_o_auth_token) | **POST** /oauth/token | Exchange a code or refresh token
[**get_o_auth_user_info**](OAuthServerApi.md#get_o_auth_user_info) | **GET** /oauth/userinfo | Get the signed-in user
[**register_o_auth_client**](OAuthServerApi.md#register_o_auth_client) | **POST** /oauth/register | Register an OAuth client
[**revoke_o_auth_token**](OAuthServerApi.md#revoke_o_auth_token) | **POST** /oauth/revoke | Revoke a token



## delete_o_auth_client

> delete_o_auth_client(client_id)
Delete an OAuth client

Client deletion (RFC 7592). Send the `registration_access_token` from the registration response as `Authorization: Bearer <token>` to the `registration_client_uri`.  Every grant of the client is revoked: its access and refresh tokens stop working at once, its unused codes too, and it leaves every user's Connected apps. The `client_id` stops working.  A client registered before registration access tokens existed has none and cannot be deleted here. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**client_id** | **String** | The `client_id`, starting with late_cid_. | [required] |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## exchange_o_auth_token

> models::OAuthTokenResponse exchange_o_auth_token(grant_type, client_id, client_secret, code, redirect_uri, code_verifier, refresh_token, scope, resource)
Exchange a code or refresh token

The token endpoint (RFC 6749). Send `application/x-www-form-urlencoded` (a JSON body is also read). Confidential clients authenticate with `client_secret` in the body (`client_secret_post`) or HTTP Basic (`client_secret_basic`); public clients send only `client_id`.  - `authorization_code`: send `code`, the same `redirect_uri` as the authorization request, and `code_verifier`. A code is single-use and expires after 10 minutes. - `refresh_token`: send `refresh_token`. Every refresh returns a new refresh token and retires the one you sent. Pass `scope` to narrow the new tokens to a subset of the grant. - A retired refresh token keeps working for 60 seconds. The same client sending it again in that time usually gets the same new tokens the first refresh returned (best effort), so concurrent refreshes usually end on one token. - After those 60 seconds it works until its replacement is used, so a lost response does not log the user out. - Refresh token reuse: a retired refresh token sent again after that, once its replacement has been used, answers `invalid_grant` with `Refresh token reused. Use your newest refresh token, or start a new authorization.` - Only that token is refused: the grant and the current access and refresh tokens keep working.  Responses are sent with `Cache-Control: no-store`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**grant_type** | **String** |  | [required] |
**client_id** | **String** |  | [required] |
**client_secret** | Option<**String**> | Confidential clients using client_secret_post. |  |
**code** | Option<**String**> | authorization_code only. |  |
**redirect_uri** | Option<**String**> | authorization_code only. Must equal the one sent to /oauth/authorize. |  |
**code_verifier** | Option<**String**> | authorization_code only. The PKCE verifier whose S256 hash was the code_challenge. |  |
**refresh_token** | Option<**String**> | refresh_token only. |  |
**scope** | Option<**String**> | refresh_token only. A subset of the granted scope. |  |
**resource** | Option<**String**> | Optional RFC 8707 resource indicator. Must match the one sent to /oauth/authorize, if any. |  |

### Return type

[**models::OAuthTokenResponse**](OAuthTokenResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_o_auth_user_info

> models::GetOAuthUserInfo200Response get_o_auth_user_info()
Get the signed-in user

Who authorized the access token (OpenID Connect userinfo claims). Only an OAuth access token is accepted: an API key answers 401. `email` and `email_verified` need the `email` scope; a claim with no value is left out. Also answers POST. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetOAuthUserInfo200Response**](getOAuthUserInfo_200_response.md)

### Authorization

[oauth2](../README.md#oauth2)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## register_o_auth_client

> models::OAuthClientRegistration register_o_auth_client(register_o_auth_client_request)
Register an OAuth client

Open dynamic client registration (RFC 7591): no API key and no approval step. Register once per app (or per install for native and MCP clients) and keep the `client_id`.  - `redirect_uris`: 1 to 10. https URIs, http loopback (`http://127.0.0.1`, `http://[::1]`, `http://localhost`, any port) and private-use app schemes (`myapp://callback`) are accepted. No fragments or embedded credentials. At `/oauth/authorize` the `redirect_uri` must match one exactly, except the port of a loopback URI. - `token_endpoint_auth_method`: `none` (public client, the default), `client_secret_post` or `client_secret_basic` (confidential). PKCE is required for every client either way. - `scope`: what the client may request, from the scopes of the `oauth2` security scheme. Omit it to allow every resource scope (`email` must be named). - `logo_uri`: shown on the consent screen. Kept only when it is a public https URL on the same registrable domain as every non-loopback redirect URI; otherwise dropped without an error. - The response carries a `registration_access_token` and a `registration_client_uri`: send `DELETE` there with the token to delete the client (RFC 7592). There is no endpoint to update a client: register a new one. - Google Antigravity (public client, every redirect URI on `antigravity.google`) registering exactly the metadata of an earlier registration gets a shared client back, the same `client_id` every time, without `registration_access_token` or `registration_client_uri`: nobody can delete a shared client. - Limited to 60 requests a minute and 20 new clients a minute per IP address (an IPv6 address counts by its /64). A registration answered with a shared client creates no client. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**register_o_auth_client_request** | [**RegisterOAuthClientRequest**](RegisterOAuthClientRequest.md) |  | [required] |

### Return type

[**models::OAuthClientRegistration**](OAuthClientRegistration.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## revoke_o_auth_token

> revoke_o_auth_token(token, client_id, token_type_hint, client_secret)
Revoke a token

Token revocation (RFC 7009). Send a current access token or any refresh token of the authorization, one already retired by a refresh included, as `token`, with the same client authentication as the token endpoint.  Revoking either one ends the whole authorization: every access and refresh token of that grant stops working at once, and the app leaves the user's Connected apps.  Answers 200 with an empty body whether or not the token was live, so a revoked, expired or unknown token tells you nothing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**token** | **String** |  | [required] |
**client_id** | **String** |  | [required] |
**token_type_hint** | Option<**String**> | Accepted and ignored. |  |
**client_secret** | Option<**String**> | Confidential clients using client_secret_post. |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

