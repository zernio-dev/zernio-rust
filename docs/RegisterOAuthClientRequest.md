# RegisterOAuthClientRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_name** | **String** | Shown on the consent screen and in Connected apps. Cut to 200 characters. | 
**redirect_uris** | **Vec<String>** |  | 
**token_endpoint_auth_method** | Option<**TokenEndpointAuthMethod**> |  (enum: none, client_secret_post, client_secret_basic) | [optional][default to None]
**grant_types** | Option<**Vec<GrantTypes>**> | Unknown values are ignored. Default [authorization_code]; refresh works either way. (enum: authorization_code, refresh_token) | [optional]
**response_types** | Option<**Vec<ResponseTypes>**> |  (enum: code) | [optional]
**scope** | Option<**String**> | Space-separated scopes. Unknown scopes are refused. | [optional]
**logo_uri** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


