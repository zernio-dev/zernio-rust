# VerifyCredential200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**valid** | Option<**bool**> |  | [optional]
**user_id** | Option<**String**> |  | [optional]
**name** | Option<**String**> | Display name of the credential's owner. | [optional]
**email** | Option<**String**> | Email of the credential's owner. Null for an OAuth token whose grant lacks the email scope, unless the user approved it before 16 December 2026. Use GET /api/oauth/userinfo with the email scope to read it. | [optional]
**auth_type** | Option<**AuthType**> |  (enum: api_key, oauth, session) | [optional]
**scope** | Option<**String**> | Granted OAuth scopes, space-separated. Null for API keys. | [optional]
**audience** | Option<**String**> | Resource the OAuth token was issued for (RFC 8707), for example https://mcp.zernio.com/mcp. Null for API keys and for tokens issued without one. | [optional]
**client_id** | Option<**String**> | OAuth client the token was issued to (its client_id). Null for API keys. | [optional]
**workspace_id** | Option<**String**> | The workspace the credential acts in: for an OAuth token, the one the user picked on the consent screen. Key your stored connection on userId and workspaceId. Null for a credential of an account with no workspace yet. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


