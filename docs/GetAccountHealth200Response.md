# GetAccountHealth200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | Option<**String**> |  | [optional]
**platform** | Option<**String**> |  | [optional]
**integration_lane** | Option<**IntegrationLane**> | TikTok only. The TikTok integration the account is connected through: business (TikTok for Business, Accounts API) or developer (the original integration). Absent on other platforms. (enum: business, developer) | [optional]
**send_cap** | Option<[**models::GetAccountHealth200ResponseSendCap**](GetAccountHealth200ResponseSendCap.md)> |  | [optional]
**push** | Option<**Push**> | Google and Microsoft only: state of the provider change-notification subscriptions behind `message.received` and `calendar.event.*`. `pending` means a granted area has no live subscription yet (retried every 6 hours), `failed` that renewals keep failing (reconnect the account). (enum: active, pending, failed, not_applicable) | [optional]
**mailbox** | Option<[**models::GetAccountHealth200ResponseMailbox**](GetAccountHealth200ResponseMailbox.md)> |  | [optional]
**sent_items_sync** | Option<**SentItemsSync**> | Microsoft only: how mail sent from the user's own mail client reaches `message.sent`. `poll` while Microsoft will not give Zernio a working Sent Items subscription for this mailbox (read every 5 minutes), `push` otherwise. (enum: push, poll) | [optional]
**username** | Option<**String**> |  | [optional]
**display_name** | Option<**String**> |  | [optional]
**status** | Option<**Status**> | Overall health status (enum: healthy, warning, error) | [optional]
**token_status** | Option<[**models::GetAccountHealth200ResponseTokenStatus**](GetAccountHealth200ResponseTokenStatus.md)> |  | [optional]
**permissions** | Option<[**models::GetAccountHealth200ResponsePermissions**](GetAccountHealth200ResponsePermissions.md)> |  | [optional]
**issues** | Option<**Vec<String>**> | List of issues found | [optional]
**recommendations** | Option<**Vec<String>**> | Actionable recommendations to fix issues | [optional]
**owner_user_id** | Option<**String**> | User id of the profile owner, not necessarily the team member who connected the account. | [optional]
**disconnect_reason** | Option<**String**> | Why the connection is broken or its token refresh is failing, from the most recent current cause. Null when the connection is healthy, including when the account is unhealthy for another reason (analytics, messaging restriction, missing analytics scopes, Meta phone status), or when no cause is stored. | [optional]
**disconnection_type** | Option<**DisconnectionType**> | intentional: deliberately disconnected by the user or by Zernio (for example a plan downgrade), not a token failure. unintentional: token expired or revoked, or an auth failure. Null when disconnectReason is null. (enum: intentional, unintentional, ) | [optional]
**unhealthy_since** | Option<**String**> | When the earliest current stored cause was recorded (the start of the outage); for an intentional disconnect, when it was disconnected. Null when the connection is healthy, including when the account is unhealthy for another reason (analytics, messaging restriction, missing analytics scopes, Meta phone status), or when unknown. | [optional]
**provider_error** | Option<[**models::AuthProviderError**](AuthProviderError.md)> |  | [optional]
**analytics_sync** | Option<[**models::GetAllAccountsHealth200ResponseAccountsInnerAnalyticsSync**](GetAllAccountsHealth200ResponseAccountsInnerAnalyticsSync.md)> |  | [optional]
**analytics_off** | Option<[**models::AnalyticsOff**](AnalyticsOff.md)> |  | [optional]
**inbound_activity** | Option<[**models::InboundActivity**](InboundActivity.md)> | Present on WhatsApp, Instagram and Facebook accounts. An active WhatsApp number with no inbound message or comment 24 hours after its latest connect gets an entry in issues, which never changes status. Null for accounts connected before tracking shipped, until their first inbound event or next connect. | [optional]
**publishing_restriction** | Option<[**models::GetAllAccountsHealth200ResponseAccountsInnerPublishingRestriction**](GetAllAccountsHealth200ResponseAccountsInnerPublishingRestriction.md)> |  | [optional]
**messaging_restriction** | Option<[**models::GetAllAccountsHealth200ResponseAccountsInnerMessagingRestriction**](GetAllAccountsHealth200ResponseAccountsInnerMessagingRestriction.md)> |  | [optional]
**coexistence_history_sync** | Option<[**models::CoexistenceHistorySync**](CoexistenceHistorySync.md)> | WhatsApp accounts only. Null when no request ran for the current connection, and on numbers that are not in coexistence. | [optional]
**platform_connection** | Option<[**models::GetAccountHealth200ResponsePlatformConnection**](GetAccountHealth200ResponsePlatformConnection.md)> |  | [optional]
**line_webhook** | Option<[**models::GetAccountHealth200ResponseLineWebhook**](GetAccountHealth200ResponseLineWebhook.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


