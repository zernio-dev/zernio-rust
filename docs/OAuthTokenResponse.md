# OAuthTokenResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_token** | **String** | Send as Authorization: Bearer. Starts with late_at_. | 
**token_type** | **TokenType** |  (enum: bearer) | 
**expires_in** | **i32** | Seconds until the access token expires (3600). | 
**refresh_token** | **String** | Starts with late_rt_. Lasts 30 days and is replaced by a new one on every refresh. | 
**scope** | **String** | Space-separated scopes the tokens carry. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


