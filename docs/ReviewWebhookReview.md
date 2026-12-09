# ReviewWebhookReview

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Platform review ID (e.g. \"accounts/123/locations/456/reviews/789\" for Google Business Profile). | 
**platform** | **Platform** | Platform the review originated on (Google Business Profile or Facebook Pages). (enum: googlebusiness, facebook) | 
**rating** | Option<**i32**> | Star rating the reviewer gave. Null for a Facebook recommendation without stars. | 
**recommendation_type** | Option<**RecommendationType**> | Facebook only. Whether the reviewer recommended the Page. (enum: positive, negative) | [optional]
**text** | **String** | Review text content. May be empty if the reviewer left only a rating. | 
**reviewer** | [**models::ReviewWebhookReviewReviewer**](ReviewWebhookReviewReviewer.md) |  | 
**created_at** | **String** |  | 
**has_reply** | **bool** | Whether the connected account has replied to this review. | 
**reply** | Option<[**models::ReviewWebhookReviewReply**](ReviewWebhookReviewReply.md)> |  | [optional]
**replies** | Option<[**Vec<models::ReviewWebhookReviewRepliesInner>**](ReviewWebhookReviewRepliesInner.md)> | Facebook only: every comment on the review, the Page's own replies and the reviewer's answers alike, in thread order (each top-level comment, oldest first, followed by its answers).  Up to 25 top-level comments and 25 answers to each. reply is the first top-level comment of the Page. Empty on review.new. Absent on Google Business Profile. | [optional]
**review_url** | Option<**String**> | Same link as reviewUrl in GET /v1/inbox/reviews. Facebook: the review itself. Google Business Profile: a Google Maps search for the location's name, the same for every review of the location, because Google gives no link to one review. Absent when Google Business Profile has no location name. | [optional]
**photos** | Option<[**Vec<models::ReviewWebhookReviewPhotosInner>**](ReviewWebhookReviewPhotosInner.md)> | Google Business Profile only, absent on Facebook. Photos the reviewer attached (videos are left out), the same list as photos in GET /v1/inbox/reviews. Empty when there are none. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


