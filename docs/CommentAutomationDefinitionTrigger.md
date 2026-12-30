# CommentAutomationDefinitionTrigger

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** | `comment.keyword` for a comment on a post or reel. The `comment.received` event starts an event automation, not comment to DM. (enum: comment.keyword, comment.live, story.reply, story.mention) | 
**profile_id** | **String** |  | 
**account_id** | **String** | The account it answers on, on the profile. It cannot change once saved. | 
**platform_post_id** | Option<**String**> | The platform post or story it answers, or the Meta ad id when targetType is ad. With platformPostId and postId both null, it answers every one on the account. Null with a postId: it answers nothing until that post publishes. One active automation per post. | [optional]
**target_type** | Option<**TargetType**> | ad: platformPostId is a Meta ad id, an ad of the profile ad accounts running on this account, and a comment on any post of that ad answers: its placement and dynamic creative variants, its story and its Instagram media. comment.keyword on Instagram and Facebook only. (enum: post, ad) | [optional][default to Post]
**post_id** | Option<**String**> | A Zernio post. A scheduled one is answered once it publishes. | [optional]
**post_title** | Option<**String**> |  | [optional]
**filter** | [**models::CommentAutomationFilter**](CommentAutomationFilter.md) |  | 
**entry** | **Vec<String>** | The nodes a run starts at. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


