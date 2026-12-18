# WebhookPayloadCommentUpdatedComment

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Platform comment ID | 
**post_id** | Option<**String**> | Internal post ID (null for posts not published through Zernio) | 
**platform_post_id** | **String** | Platform's post ID | 
**platform** | **String** | `facebook` or `tiktok`. | 
**text** | **String** | Comment text. After an edit it is the new text. A hide or unhide event can carry no text, and then it is empty. | 
**author** | [**models::WebhookPayloadCommentUpdatedCommentAuthor**](WebhookPayloadCommentUpdatedCommentAuthor.md) |  | 
**created_at** | Option<**String**> | Absent when the platform's event carries no creation time. | [optional]
**is_reply** | Option<**bool**> | Absent when the platform's event does not say. | [optional]
**parent_comment_id** | Option<**String**> |  | 
**change** | **Change** | `edited` on Facebook only: TikTok comments cannot be edited. (enum: edited, hidden, unhidden) | 
**is_hidden** | **bool** | Whether the comment is hidden after this change. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


