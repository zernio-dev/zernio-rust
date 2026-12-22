# ErrorResponseDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**Stage**> | Meta ad create failures only. The step that failed:  - `media`: image/video download or upload. - `campaign` - `adset` - `creative` - `ad`: the ad POST itself, where Meta's code 31 / 3858385 hold and 100 / 1359188 payment rejections land. - `activation`: switching the created objects on. No longer returned: a refused switch to ACTIVE now answers 201 with an `activation_failed:` warning and the objects kept PAUSED. - `other`: a read or check before any write.  (enum: media, campaign, adset, creative, ad, activation, other) | [optional]
**ad_account_id** | Option<**String**> | Meta ad create failures only. The ad account the request wrote to (`act_...`). | [optional]
**created_objects** | Option<[**Vec<models::ErrorResponseDetailsCreatedObjectsInner>**](ErrorResponseDetailsCreatedObjectsInner.md)> | Meta ad create failures only. Every object this request created before failing, in creation order. Objects you referenced (an existing campaign, ad set, creative or video) are never listed and never deleted. | [optional]
**unconfirmed_write** | Option<[**models::ErrorResponseDetailsUnconfirmedWrite**](ErrorResponseDetailsUnconfirmedWrite.md)> |  | [optional]
**quota_exhausted** | Option<**bool**> | Google Ads, YouTube Data API and YouTube Analytics 429 only. True when the upstream Google quota is spent rather than a Zernio limit. | [optional]
**quota_scope** | Option<**QuotaScope**> | Google Ads and YouTube Analytics 429 only, when the scope is known. DEVELOPER is the shared budget (the developer token for Google Ads, the Google Cloud project for YouTube Analytics); ACCOUNT is your ad account (Google Ads only). (enum: DEVELOPER, ACCOUNT) | [optional]
**budget_scope** | Option<**BudgetScope**> | Zernio Google Ads burst-limit 429 only (never set alongside `quotaExhausted`). `account` is the limit of 15 requests per minute per connected Google Ads account; `user` is the ceiling of 120 requests per minute per Zernio user across all their Google Ads accounts. Both clear within a minute. (enum: account, user) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


