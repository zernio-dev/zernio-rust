# GetRedditPostComments200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**post** | Option<[**models::RedditPost**](RedditPost.md)> | The post header; null when Reddit omits it (deleted post). | [optional]
**items** | Option<[**Vec<models::RedditComment>**](RedditComment.md)> |  | [optional]
**more** | Option<**Vec<String>**> | Ids of comments Reddit left out of this page, at any depth. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


