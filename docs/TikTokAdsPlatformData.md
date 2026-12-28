# TikTokAdsPlatformData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**placements** | Option<**HashSet<Placements>**> | The apps the new ad group delivers on (TikTok `placement_type: PLACEMENT_TYPE_NORMAL` with these `placements`). Omit it for automatic placements, the default.  - `PLACEMENT_TIKTOK`: TikTok. - `PLACEMENT_PANGLE`: TikTok Ad Network (formerly Pangle). Leave it out to keep ads off third-party apps. - `PLACEMENT_GLOBAL_APP_BUNDLE`: News Feed App Series (CapCut, Fizzo).  Rules:  - With `smartPlus: true`, omitting it runs `conversions` on TikTok only and leaves the other goals to TikTok. - A 400 with `adSetId` (change an existing ad group with PUT /v1/ads/ad-sets/{adSetId}). - `targeting.behaviors` works only with TikTok as the sole placement, so it takes only `[\"PLACEMENT_TIKTOK\"]` (400 otherwise). Without this field, behaviors still pin the ad group to TikTok. - TikTok may refuse a placement for an objective (Product Sales runs on TikTok only); its error is returned as is.  (enum: PLACEMENT_TIKTOK, PLACEMENT_PANGLE, PLACEMENT_GLOBAL_APP_BUNDLE) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


