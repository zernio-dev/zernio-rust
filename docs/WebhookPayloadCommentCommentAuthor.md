# WebhookPayloadCommentCommentAuthor

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Author's platform ID | 
**username** | Option<**String**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**picture** | Option<**String**> |  | [optional]
**is_own_account** | Option<**bool**> | True when this comment was authored by the connected account itself. Absent means not evaluated, never \"not the account\".  - Instagram and Facebook realtime webhooks: populated (Meta re-delivers the account's own replies as comments events). - TikTok: TikTok's own owner flag when Zernio can read the new comment back on arrival (the same read fills username, name and picture). - TikTok, when that read finds nothing: inferred. Comments created through this API are always flagged, and once the account's own author identifier is known, every author is compared against it. - LinkedIn: populated when author.id is present; true when it equals the actor URN Zernio comments as for this account (organization URN for a page, urn:li:person URN for a member). - YouTube: populated when author.id is present; true when it equals the connected channel's ID.  | [optional]
**instagram_profile** | Option<[**models::WebhookPayloadCommentCommentAuthorInstagramProfile**](WebhookPayloadCommentCommentAuthorInstagramProfile.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


