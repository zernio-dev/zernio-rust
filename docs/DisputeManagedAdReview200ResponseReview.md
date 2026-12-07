# DisputeManagedAdReview200ResponseReview

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_id** | **String** |  | 
**status** | **Status** |  (enum: pending, approved, rejected, paused) | 
**reason** | **String** | Why the ad did not pass or was paused. | 
**stage** | **Stage** | `checking` while the automatic check runs (seconds to minutes), `staff_review` while a person checks it, then the decision: `passed`, `not_passed` or `paused`. (enum: checking, staff_review, passed, not_passed, paused) | 
**message** | **String** | The sentence to show. | 
**expected_by** | **String** | When a person should have checked the ad. Only on `staff_review`. | 
**disputed_at** | Option<**String**> |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


