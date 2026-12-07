# GetInboxConversation200ResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> |  | [optional]
**account_username** | Option<**String**> |  | [optional]
**page_id** | Option<**String**> | The bare Facebook Page id behind the account, for Facebook and Instagram connected through Facebook Login. Null when the account has no Facebook Page. | [optional]
**platform** | Option<**String**> |  | [optional]
**status** | Option<**Status**> |  (enum: active, archived) | [optional]
**participant_name** | Option<**String**> |  | [optional]
**content_not_retained** | Option<**bool**> | True when this team does not retain content, so the content fields of this row are null. Identifiers and metadata stay. | [optional]
**participant_id** | Option<**String**> |  | [optional]
**participant_verified_type** | Option<**ParticipantVerifiedType**> | X verified badge type. Only present for X conversations. (enum: blue, government, business, none) | [optional]
**business_scoped_user_id** | Option<**String**> | WhatsApp only. Meta business-scoped user ID (BSUID), the stable identity anchor; present when Meta has sent it for this participant. | [optional]
**whatsapp_username** | Option<**String**> | WhatsApp only. The participant's WhatsApp username (e.g. `jane.shop`, no leading @). Not a stable identifier, because users can change it: useful for display, not recommended as an identity anchor. Captured from inbound messages, so older threads fill in on their next inbound. | [optional]
**last_message** | Option<**String**> |  | [optional]
**last_message_at** | Option<**String**> |  | [optional]
**updated_time** | Option<**String**> |  | [optional]
**participants** | Option<[**Vec<models::ConnectTradeDeskAdsPartner200ResponseAdvertisersInner>**](ConnectTradeDeskAdsPartner200ResponseAdvertisersInner.md)> |  | [optional]
**instagram_profile** | Option<[**models::ListInboxConversations200ResponseDataInnerInstagramProfile**](ListInboxConversations200ResponseDataInnerInstagramProfile.md)> |  | [optional]
**metadata** | Option<[**models::InboxConversationAdMetadata**](InboxConversationAdMetadata.md)> |  | [optional]
**ad_attribution** | Option<[**models::ConversationAdAttribution**](ConversationAdAttribution.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


