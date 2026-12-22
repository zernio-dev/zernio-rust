# AppleAdsPlatformData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**app_id** | Option<**String**> | The App Store id of the app: the digits after `id` in its App Store URL. Required for a new campaign. | [optional]
**default_bid** | Option<**f64**> | The ad group's max cost per tap (CPT), in the ad account currency. Required, except in a campaign that bids automatically, which refuses it. | [optional]
**target_cost_per_install** | Option<**f64**> | Makes a new campaign bid automatically (Apple's Maximize Conversions): the average cost per install Apple aims for, in the ad account currency. A goal, not a cap.  The campaign starts with one ad group whose searches Apple picks, so `defaultBid`, `searchMatch`, `devices`, `customerType`, `keywords` and targeting are refused with it; add your own keywords in another ad group with `existingCampaignId`. | [optional]
**search_match** | Option<**bool**> | Lets Apple match the ad group to searches from the app's metadata. Off when omitted. | [optional]
**devices** | Option<**Vec<Devices>**> | The devices the ad group shows on. (enum: IPHONE, IPAD) | [optional]
**customer_type** | Option<**CustomerType**> | Who the new ad group reaches: `all` (the default), `new` (people who never downloaded the campaign's app) or `returning` (people who already did). (enum: all, new, returning) | [optional]
**product_page_id** | Option<**String**> | A custom product page of the campaign's app, by its App Store Connect id: the ad opens it instead of the default App Store page. The page must be visible. Refused in a new campaign with `targetCostPerInstall`. Required with `adSetId`, which adds this ad to an existing ad group. | [optional]
**french_business** | Option<**bool**> | The new campaign's Sapin Law answer: `true` when the advertiser is a French business, `false` when not, unanswered when omitted. Apple may limit or pause delivery in France while it is unanswered, and takes it only at creation (change it later in Apple Ads). | [optional]
**invoice_detail** | Option<[**models::AppleAdsInvoiceDetail**](AppleAdsInvoiceDetail.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


