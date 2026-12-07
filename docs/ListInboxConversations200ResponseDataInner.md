# ListInboxConversations200ResponseDataInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Opaque conversation identifier. Pass it back verbatim to any /v1/inbox/conversations/{conversationId} route; do not assume a fixed format. | [optional]
**platform** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> |  | [optional]
**account_username** | Option<**String**> |  | [optional]
**page_id** | Option<**String**> | The bare Facebook Page id behind the account, for Facebook and Instagram connected through Facebook Login. Null when the account has no Facebook Page. | [optional]
**participant_id** | Option<**String**> |  | [optional]
**participant_name** | Option<**String**> |  | [optional]
**content_not_retained** | Option<**bool**> | True when this team does not retain content, so the content fields of this row are null. Identifiers and metadata stay. | [optional]
**participant_picture** | Option<**String**> | Avatar URL, or null when none is known. Instagram serves a signed CDN link that expires after a few days. An expired or missing Instagram picture is re-fetched when the conversation is listed (at most every 6 hours per participant), so a refreshed link may appear on the next read. | [optional]
**participant_verified_type** | Option<**ParticipantVerifiedType**> | X verified badge type. Only present for X conversations. (enum: blue, government, business, none) | [optional]
**business_scoped_user_id** | Option<**String**> | WhatsApp only. Meta business-scoped user ID (BSUID), the stable identity anchor; present when Meta has sent it for this participant. | [optional]
**whatsapp_username** | Option<**String**> | WhatsApp only. The participant's WhatsApp username (e.g. `jane.shop`, no leading @). Not a stable identifier, because users can change it: useful for display, not recommended as an identity anchor. Captured from inbound messages, so older threads fill in on their next inbound. | [optional]
**last_message** | Option<**String**> |  | [optional]
**updated_time** | Option<**String**> |  | [optional]
**updated_at** | Option<**String**> | When Zernio last wrote this conversation (a new message, a status change, participant details). The key `updatedSince` filters and orders on. Absent on a conversation read live from the platform. | [optional]
**status** | Option<**Status**> |  (enum: active, archived) | [optional]
**unread_count** | Option<**i32**> | Number of unread incoming messages, capped at 1000. Read from a replica, so it can trail a conversation you just marked read by a few seconds. | [optional]
**thread_control** | Option<**ThreadControl**> | Present once a handover has touched the thread (WhatsApp, Facebook, Instagram). ai_agent: Meta Business Agent answers (WhatsApp) and new inbound arrive flagged metadata.standby; app: you hold control; other: another app does (a WhatsApp partner, or a Messenger / Instagram receiver such as Page Inbox). Change it with POST /v1/inbox/conversations/{conversationId}/thread-control. (enum: app, ai_agent, other) | [optional]
**folder** | Option<**Folder**> | Present only on items listed with folder=requests: a Message Request the account has not accepted yet. (enum: requests) | [optional]
**is_group** | Option<**bool**> | iMessage only, true for a group thread. Manage it through the /v1/imessage/groups/{conversationId} endpoints. | [optional]
**url** | Option<**String**> | Direct link to open the conversation on the platform (if available) | [optional]
**instagram_profile** | Option<[**models::ListInboxConversations200ResponseDataInnerInstagramProfile**](ListInboxConversations200ResponseDataInnerInstagramProfile.md)> |  | [optional]
**metadata** | Option<[**models::InboxConversationAdMetadata**](InboxConversationAdMetadata.md)> |  | [optional]
**ad_attribution** | Option<[**models::ConversationAdAttribution**](ConversationAdAttribution.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


