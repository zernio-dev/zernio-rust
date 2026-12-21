# UpdateAdRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**validate_only** | Option<**bool**> | Meta only. Sends every write of this update to Meta with `execution_options: [\"validate_only\"]`. Meta checks it and changes nothing; Zernio stores nothing and fires no webhook.  - Answers `200` with `{ validateOnly: true, results, message }`, the shape of a validateOnly POST /v1/ads/create.  - The checks Zernio runs before the write (body, bid strategy, live ads allowance) run as for a real update.  - `true` on any other platform is a 400 naming `validateOnly`; `false` is ignored.  - Cannot be combined with `stage` (400 `mutually_exclusive_fields`). Counts toward the Meta ad account write guard.  - Idempotency-Key storage is bypassed, so the real update can reuse the key.  - A `creative` other than `existingCreativeId` is a 400: a dry run returns no creative id to link to the ad. Check a new creative with POST /v1/ads/creatives and `validateOnly`, create it, then send its id as `creative.existingCreativeId`.  | [optional]
**stage** | Option<**bool**> | Send true to stage this change instead of applying it. Nothing is written; the response is `202` with the staged change and its diff. Apply it with POST /v1/ads/changes/{changeId}/confirm. Meta, Google, TikTok (not ad `targeting`), X, Snapchat, Reddit, LinkedIn, Pinterest and Microsoft; cannot be combined with `validateOnly` or `dryRun`. | [optional]
**headlines** | Option<[**Vec<models::GoogleRsaHeadline>**](GoogleRsaHeadline.md)> | Google Search and Display only. Replaces the complete headline list. Search takes 3-15, Display 1-5 and rejects pinnedField; the count is checked once the ad's channel is known. No padding or truncation on update. | [optional]
**descriptions** | Option<[**Vec<models::GoogleRsaDescription>**](GoogleRsaDescription.md)> | Google Search and Display only. Replaces the complete description list. Search takes 2-4, Display 1-5 and rejects pinnedField. No padding or truncation on update. | [optional]
**final_urls** | Option<**Vec<String>**> | Google Search and Display only. Replaces final URLs. Omitted lists stay unchanged. For Performance Max use assetGroup.finalUrl. | [optional]
**path1** | Option<**String**> | Google Search only. First display path shown after the domain in the ad URL. Send an empty string to clear it. | [optional]
**path2** | Option<**String**> | Google Search only. Second display path, shown after path1. Google requires path1 when path2 is set. Send an empty string to clear it. | [optional]
**asset_group** | Option<[**models::GooglePmaxAssetGroupUpdate**](GooglePmaxAssetGroupUpdate.md)> | Google Performance Max only. Replaces whole asset roles on the ad's asset group. Returns 422 on any other platform or channel. | [optional]
**demand_gen** | Option<[**models::GoogleDemandGenUpdate**](GoogleDemandGenUpdate.md)> | Google Demand Gen only. Returns 422 on any other platform or channel. | [optional]
**status** | Option<**Status**> |  (enum: active, paused) | [optional]
**budget** | Option<[**models::UpdateAdRequestBudget**](UpdateAdRequestBudget.md)> |  | [optional]
**targeting** | Option<[**models::UpdateAdRequestTargeting**](UpdateAdRequestTargeting.md)> |  | [optional]
**creative** | Option<[**models::UpdateAdRequestCreative**](UpdateAdRequestCreative.md)> |  | [optional]
**name** | Option<**String**> | Rename the ad. Now propagated to Meta (POST /{ad-id}); non-Meta platforms return 501. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


