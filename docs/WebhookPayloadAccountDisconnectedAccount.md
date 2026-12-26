# WebhookPayloadAccountDisconnectedAccount

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** | The account's unique identifier (same as used in /v1/accounts/{accountId}) | 
**profile_id** | **String** | The profile's unique identifier this account belongs to | 
**platform** | **String** |  | 
**username** | **String** |  | 
**display_name** | Option<**String**> |  | [optional]
**disconnection_type** | **DisconnectionType** | intentional: removed on purpose, for example with DELETE /v1/accounts/{accountId} or by a switch to the Free plan for the accounts over its limit. The account is deleted permanently 1 hour later unless the same account is reconnected within that hour.  unintentional: the connection broke (token expired or revoked, access lost on the platform). The account stays in Zernio, inactive, until it is reconnected (keeping its accountId) or removed. (enum: intentional, unintentional) | 
**reason** | **String** | Human-readable reason for the disconnection | 
**reason_code** | Option<**ReasonCode**> | IMAP mailboxes: why polling stopped, or replaced when a Google or Microsoft account took over the mailbox. Shopify stores: app_uninstalled when the merchant uninstalled the Zernio app. (enum: auth_failed, imap_disabled, tls_error, unreachable, replaced, app_uninstalled) | [optional]
**reconnect_url** | Option<**String**> | IMAP mailboxes only: a hosted link, valid seven days, that reconnects the same account in place. An unreachable server can recover automatically. | [optional]
**provider_error** | Option<[**models::AuthProviderError**](AuthProviderError.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


