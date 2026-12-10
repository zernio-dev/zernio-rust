# WebhookBlogArticle

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | The platform's article id. | 
**blog_id** | **String** | The blog id of `GET /v2/blogs`: `{accountId}.{platformBlogId}`. | 
**platform** | **Platform** |  (enum: shopify, wordpress, wix, webflow, webhook) | 
**title** | **String** |  | 
**handle** | **String** |  | 
**url** | Option<**String**> | The live address, when the platform gives one (WordPress, Wix, Webflow). | 
**publish_date** | **String** | The time the article was scheduled for. | 
**published_at** | Option<**String**> | When the platform published it. Null on `blog.article.failed`. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


