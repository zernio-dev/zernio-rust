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
**pause_reason** | Option<**PauseReason**> | Set when a vehicle ad is paused for something you fix in Merchant Center: `merchant_link_gone`, `vehicle_store_changed`, `vehicle_store_unreadable` or `vehicle_store_empty`. Null for any other pause and stage. (enum: merchant_link_gone, vehicle_store_changed, vehicle_store_unreadable, vehicle_store_empty, ) | [optional]
**can_edit** | Option<**bool**> | Whether customer edits to reviewed fields are allowed on this ad. | [optional]
**created_at** | **String** |  | 
**decided_at** | Option<**String**> |  | 
**disputed_at** | Option<**String**> | When the customer asked a person to review a rejection. Null otherwise. | [optional]
**requested_status** | Option<**RequestedStatus**> | What the create asked for: `active` switches the ad on when the Zernio check passes; `paused` (\"Create as paused\") leaves it off. Null on older reviews. (enum: active, paused, ) | [optional]
**pending_change** | [**models::ListManagedAdReviews200ResponseReviewsInnerAllOfPendingChange**](ListManagedAdReviews200ResponseReviewsInnerAllOfPendingChange.md) |  | 
**network_issues** | Option<[**Vec<models::ListManagedAdReviews200ResponseReviewsInnerAllOfNetworkIssuesInner>**](ListManagedAdReviews200ResponseReviewsInnerAllOfNetworkIssuesInner.md)> | What Meta holds against an ad it did not refuse: why it does not show everywhere, or does not run. A problem outside the ad itself reads \"We're looking into it\": Zernio is checking it. Empty when there is nothing, and on other networks. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


