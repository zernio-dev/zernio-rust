# ListManagedAdReviews200ResponseReviewsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_id** | **String** |  | 
**status** | **Status** |  (enum: pending, approved, rejected, paused) | 
**reason** | **String** | Why the ad did not pass or was paused. | 
**stage** | **Stage** | `checking` while the automatic check runs (seconds to minutes), `staff_review` while a person checks it, then the decision: `passed`, `not_passed` or `paused`. (enum: checking, staff_review, passed, not_passed, paused) | 
**message** | **String** | The sentence to show. | 
**expected_by** | **String** | When a person should have checked the ad. Only on `staff_review`. | 
**name** | Option<**String**> | The ad's name. | 
**platform** | **Platform** |  (enum: metaads, googleads) | 
**managed_ad_account_id** | **String** |  | 
**can_edit** | Option<**bool**> | Whether customer edits to reviewed fields are allowed on this ad. | [optional]
**created_at** | **String** |  | 
**decided_at** | Option<**String**> |  | 
**disputed_at** | Option<**String**> | When the customer asked a person to review a rejection. Null otherwise. | [optional]
**requested_status** | Option<**RequestedStatus**> | What the create asked for: `active` switches the ad on when the Zernio check passes; `paused` (\"Create as paused\") leaves it off. Null on older reviews. (enum: active, paused, ) | [optional]
**pending_change** | [**models::ListManagedAdReviews200ResponseReviewsInnerAllOfPendingChange**](ListManagedAdReviews200ResponseReviewsInnerAllOfPendingChange.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


