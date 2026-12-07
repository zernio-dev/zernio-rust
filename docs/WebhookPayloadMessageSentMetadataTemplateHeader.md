# WebhookPayloadMessageSentMetadataTemplateHeader

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**format** | **Format** | Header format. (enum: text, image, video, document, location) | 
**text** | Option<**String**> | Text headers only. The header text with its variables filled in. | [optional]
**media_url** | Option<**String**> | Image, video and document headers only. The link the send carried. Absent when the media was sent by id or the link is on Meta's CDN (an expiring URL, such as the approval sample). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


