# StagedAdChange

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | The change id, used in /v1/ads/changes/{changeId}. | 
**r#type** | **Type** | Which write was staged: a status route, an update route (campaign, ad set, ad), the campaign targeting route or a create route. `operation` is any other ads write, staged as its request and named by `request`. It has no live read, so its diff shows the sent values only. (enum: campaign_status, ad_set_status, ad_status, campaign_update, ad_set_update, ad_update, campaign_targeting, ad_create, campaign_create, ad_set_create, operation) | 
**request** | Option<[**models::StagedAdChangeRequest**](StagedAdChangeRequest.md)> |  | [optional]
**platform** | **String** | The ad platform of the object, as the write route names it. | 
**account_id** | **String** | The connected account the write goes through. | 
**ad_account_id** | **String** | The ad account id on the platform. | 
**target_id** | Option<**String**> | The object the change applies to: the platform campaign id, the platform ad set id, or the Zernio ad id. A write staged as its request with no such object carries the last id of its path. Null when there is none, as for a create. | 
**target_name** | Option<**String**> | The name of the object when the change was staged, or the name a create will give it. Null when it is not known. | [optional]
**creates** | Option<**bool**> | Present and true when the change creates a new object. Every diff entry then has `before: null` and `beforeAvailable: false`. | [optional]
**left_behind** | Option<[**Vec<models::CreateTransferRequestReference>**](CreateTransferRequestReference.md)> | Only on a failed change that makes an object, when its failure recorded objects it left on the ad network. Staging the change again makes them a second time at confirm. | [optional]
**restaged** | Option<**bool**> | Present and true on a failed change that a new change was already staged from. It cannot be staged again. | [optional]
**status** | **Status** | - `staged`: waiting to be confirmed or discarded. - `confirming`: a confirm is running. A change left here for about 18 minutes ends as `failed` with error code `change_outcome_unknown`, and is never applied again automatically. - `confirmed`: applied. `result` holds what the write returned. - `failed`: not applied. `error` says why.  (enum: staged, confirming, confirmed, failed) | 
**diff** | [**Vec<models::StagedAdChangeDiffInner>**](StagedAdChangeDiffInner.md) | One entry per value of the staged request that the write would change.  - A nested field is flattened: each leaf is one entry under its dotted path (`budget.amount`, `targeting.ageMin`, `creative.headline`). - A list is one entry. - A leaf whose value on the ad network already equals the requested value is left out, so the list can be empty. - `stage` and other flags that only steer the write are never listed.  | 
**body** | **std::collections::HashMap<String, serde_json::Value>** | The stored request body of the change: what the confirm sends. For type `operation` it is the body of the staged request, without its path and query values, and it is empty for a write that has no body.  It holds the keys that `diff` leaves out: `accountId`, `adAccountId`, `allowSharedBudgetUpdate`, and every value equal to the one on the ad network. To edit a change, send this body back to PATCH /v1/ads/changes/{changeId} with the changed values in place, because the edit replaces the whole stored body.  | 
**created_by** | **String** | The user who staged the change. | 
**confirmed_by** | Option<**String**> | The user who confirmed the change. Null while nobody has, and after a confirm that left the change staged. | [optional]
**stale** | Option<**bool**> | Present and true on a staged change whose last confirm was refused with `change_target_changed`. `error` then says why. Refresh it with PATCH /v1/ads/changes/{changeId} (no body), or discard it and stage it again. | [optional]
**created_at** | **String** |  | 
**finished_at** | Option<**String**> | When the confirm ended, as `confirmed` or `failed`. A finished change is deleted 7 days later, a failed create 30 days later. | 
**result** | Option<**std::collections::HashMap<String, serde_json::Value>**> | Present once `confirmed`: the response body of the write. | [optional]
**error** | Option<[**models::StagedAdChangeError**](StagedAdChangeError.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


