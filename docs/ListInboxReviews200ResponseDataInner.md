# ListInboxReviews200ResponseDataInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Review identifier. For Google Business Profile this is the full review resource name (accounts/{accountId}/locations/{locationId}/reviews/{reviewId}), so it also encodes the location. | [optional]
**platform** | Option<**String**> |  | [optional]
**account_id** | Option<**String**> |  | [optional]
**account_username** | Option<**String**> |  | [optional]
**location_id** | Option<**String**> | Bare Google Business Profile location id the review belongs to. Google Business Profile only; absent for other platforms. | [optional]
**location_name** | Option<**String**> | Human-readable Google Business Profile location display name. Google Business Profile only; absent for other platforms. | [optional]
**reviewer** | Option<[**models::ListInboxReviews200ResponseDataInnerReviewer**](ListInboxReviews200ResponseDataInnerReviewer.md)> |  | [optional]
**rating** | Option<**i32**> | Star rating the reviewer gave, 1 to 5. Null for a Facebook recommendation without stars (see recommendationType). | [optional]
**recommendation_type** | Option<**RecommendationType**> | Facebook recommendation: positive means recommends, negative means does not recommend. Null or absent when unavailable; absent for other platforms. Independent of the numeric rating. (enum: positive, negative, ) | [optional]
**text** | Option<**String**> |  | [optional]
**created** | Option<**String**> |  | [optional]
**has_reply** | Option<**bool**> |  | [optional]
**has_photos** | Option<**bool**> | Whether the review has at least one photo. Google Business Profile only; always false for other platforms. | [optional]
**photo_count** | Option<**i32**> | Number of photos attached to the review (photos only; videos are not counted). Google Business Profile only; 0 for other platforms. | [optional]
**photos** | Option<[**Vec<models::ListInboxReviews200ResponseDataInnerPhotosInner>**](ListInboxReviews200ResponseDataInnerPhotosInner.md)> | Photos attached to the review. Google Business Profile only; always an empty array for other platforms. | [optional]
**reply** | Option<[**models::ListInboxReviews200ResponseDataInnerReply**](ListInboxReviews200ResponseDataInnerReply.md)> |  | [optional]
**replies** | Option<[**Vec<models::ListInboxReviews200ResponseDataInnerRepliesInner>**](ListInboxReviews200ResponseDataInnerRepliesInner.md)> | Facebook only: every comment on the review, the Page's own replies and the reviewer's answers alike, in thread order (each top-level comment, oldest first, followed by its answers).  Up to 25 top-level comments and 25 answers to each. reply is the first top-level comment of the Page. Absent on Google Business Profile, which keeps a single reply. | [optional]
**review_url** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


