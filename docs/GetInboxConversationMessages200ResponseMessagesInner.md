# GetInboxConversationMessages200ResponseMessagesInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | The platform's own message id: the `wamid` on WhatsApp, the `mid` on Instagram and Facebook Messenger.  It is what `metadata.quotedMessageId` points at, the value to pass as `replyTo` on platforms that support quote-replies, and the `{messageId}` segment of the attachment-resolve URL.  Webhooks deliver the same value as `message.platformMessageId`; this response has no field by that name.  | [optional]
**conversation_id** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> |  | [optional]
**platform** | Option<**String**> |  | [optional]
**message** | Option<**String**> |  | [optional]
**content_not_retained** | Option<**bool**> | True when this team does not retain content, so the content fields of this row are null. Identifiers and metadata stay. | [optional]
**sender_id** | Option<**String**> |  | [optional]
**sender_name** | Option<**String**> |  | [optional]
**sender_verified_type** | Option<**SenderVerifiedType**> | X verified badge type. Only present for X messages. (enum: blue, government, business, none) | [optional]
**direction** | Option<**Direction**> |  (enum: incoming, outgoing) | [optional]
**created_at** | Option<**String**> |  | [optional]
**attachments** | Option<[**Vec<models::GetInboxConversationMessages200ResponseMessagesInnerAttachmentsInner>**](GetInboxConversationMessages200ResponseMessagesInnerAttachmentsInner.md)> |  | [optional]
**subject** | Option<**String**> | Reddit message subject | [optional]
**story_reply** | Option<[**models::GetInboxConversationMessages200ResponseMessagesInnerStoryReply**](GetInboxConversationMessages200ResponseMessagesInnerStoryReply.md)> |  | [optional]
**is_story_mention** | Option<**bool**> | Instagram only. True when the message is the user mentioning the account in their own story. The story itself is the `share` attachment with `originalType: \"story_mention\"`. Also set on imported history, read off Meta's `story.mention`. | [optional]
**no_renderable_content** | Option<**bool**> | Instagram and Facebook Messenger only; absent on other platforms. True when Meta withholds the content of this message from the API (its `is_unsupported` flag): `message` is empty, `attachments` is empty, and there is nothing to fetch, now or later.  Also set on an Instagram story reply delivered by webhook with neither text nor attachments, since Meta strips its media without setting `is_unsupported`.  | [optional]
**is_edited** | Option<**bool**> | True if the sender has edited this message at least once. | [optional]
**edited_at** | Option<**String**> | When the most recent edit happened. | [optional]
**edit_count** | Option<**i32**> | Total number of edits applied. | [optional]
**edit_history** | Option<[**Vec<models::InboxMessageEditHistoryEntry>**](InboxMessageEditHistoryEntry.md)> | Every prior version of the message, oldest first. | [optional]
**is_deleted** | Option<**bool**> | True if the sender has deleted (unsent) this message. The original message and attachments fields remain populated. | [optional]
**deleted_at** | Option<**String**> |  | [optional]
**delivery_status** | Option<**DeliveryStatus**> | Lifecycle status for outgoing messages. Not all platforms emit every state (see webhook support matrix). (enum: sent, delivered, read, played, failed, deleted) | [optional]
**delivered_at** | Option<**String**> |  | [optional]
**read_at** | Option<**String**> |  | [optional]
**sent_at** | Option<**String**> | Original send time for outgoing messages (used for Messenger watermark queries). | [optional]
**delivery_error** | Option<[**models::GetInboxConversationMessages200ResponseMessagesInnerDeliveryError**](GetInboxConversationMessages200ResponseMessagesInnerDeliveryError.md)> |  | [optional]
**reactions** | Option<[**Vec<models::GetInboxConversationMessages200ResponseMessagesInnerReactionsInner>**](GetInboxConversationMessages200ResponseMessagesInnerReactionsInner.md)> | Emoji reactions on this message (WhatsApp / Telegram). At most one per party in a 1:1 thread. | [optional]
**metadata** | Option<**std::collections::HashMap<String, serde_json::Value>**> | Platform-specific extras. Free-form, but commonly includes:  - `quotedMessageId`: the `id` of the message this one replies to (delivered as `message.platformMessageId` on webhooks). - `waInteractive`: a compact descriptor of WhatsApp interactive content sent (buttons / list / cta_url / flow / location_request). - `metaInteractive`: outgoing Instagram/Facebook buttons, quickReplies and template, as sent. - `templateName` / `templateLanguage` / `templateHeader` / `templateFooter` / `templateButtons`: on a WhatsApp template send, the template identity plus its rendered header (`{ format, text?, mediaUrl? }`), footer and buttons (`[{ type, text?, url?, phoneNumber? }]`); `text` is the body only. - `interactiveType` / `interactiveId`: for inbound interactive taps. - `source`: where the message reached us from, not who produced it (read `sentVia` for that). `whatsapp_business_app` / `coexistence_history` on a WhatsApp Coexistence number, `bulk-api` on a POST /v1/whatsapp/bulk send. - `deliveryChannel`: on an outgoing iMessage, the channel of the latest delivery status (`imessage`, `sms`, `rcs` or `whatsapp`). A message delivered on `imessage` turns `failed` when the provider then reports its `sms` fallback failed.  | [optional]
**sent_via** | Option<**SentVia**> | Which Zernio surface produced this outgoing message: `human` (an operator in the Zernio inbox), `api` (a call to this API), `broadcast`, `sequence`, `workflow`, `comment_automation`, or `bulk-api` (POST /v1/whatsapp/bulk). Same vocabulary as the `source` filter on the inbox analytics endpoints.  Always present, and `null` whenever the lineage is unknown: every incoming message, any outgoing message sent from the platform's own app, and every message stored before this field shipped (2026-08). Existing messages are NOT backfilled, so treat `null` as \"unknown\", never as \"sent by a human\".  (enum: human, api, broadcast, sequence, workflow, comment_automation, bulk-api, ) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


