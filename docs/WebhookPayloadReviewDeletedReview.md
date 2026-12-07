# WebhookPayloadReviewDeletedReview

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Google: full review name. Facebook: the review id from review.new. | 
**platform** | **Platform** |  (enum: googlebusiness, facebook) | 
**rating** | Option<**i32**> | Star rating the reviewer gave. Null when it was never recorded. | 
**created_at** | Option<**String**> | When the reviewer posted the review. Null when it was never recorded. Always null on Facebook. | 
**last_seen_at** | **String** | Last time Zernio saw Google return this review. On Facebook, when Meta's removal notice arrived. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


