# GetCampaignTargeting200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**devices** | Option<[**Vec<models::GetCampaignTargeting200ResponseDevicesInner>**](GetCampaignTargeting200ResponseDevicesInner.md)> |  | [optional]
**locations** | Option<[**Vec<models::GetCampaignTargeting200ResponseLocationsInner>**](GetCampaignTargeting200ResponseLocationsInner.md)> |  | [optional]
**excluded_locations** | Option<[**Vec<models::GetCampaignTargeting200ResponseExcludedLocationsInner>**](GetCampaignTargeting200ResponseExcludedLocationsInner.md)> | The negative (excluded) location criteria, same item shape as `locations` with `negative: true`. | [optional]
**excluded_locations_editable** | Option<**bool**> | Whether PUT accepts `excludedLocations` for this campaign. False on Demand Gen, which returns 400 for any exclusion. | [optional]
**languages** | Option<[**Vec<models::GetCampaignTargeting200ResponseLanguagesInner>**](GetCampaignTargeting200ResponseLanguagesInner.md)> |  | [optional]
**location_targeting_type** | Option<**LocationTargetingType**> | Who the location targeting reaches, see GoogleLocationTargetingType. Null when Google reports a legacy value (SEARCH_INTEREST) this API does not set. (enum: presence, presence_or_interest, ) | [optional]
**audience_include** | Option<**Vec<String>**> | Google Ads user list ids the campaign includes (the value PUT `audienceInclude` replaces). | [optional]
**audience_exclude** | Option<**Vec<String>**> | Google Ads user list ids the campaign excludes (the value PUT `audienceExclude` replaces). | [optional]
**audience_mode** | Option<**AudienceMode**> | How the included user lists act: observation (bid only, the campaign keeps its reach) or targeting (the campaign shows only to people on them). Null when the campaign has no audience setting. (enum: observation, targeting, ) | [optional]
**audience_mode_editable** | Option<**bool**> | Whether PUT accepts `audienceMode` for this campaign. False on Performance Max, Demand Gen, App, Smart, Local, Local Services, Hotel and Travel campaigns, which have no audience setting. | [optional]
**cached_at** | Option<**String**> | When this targeting was fetched from Google. Null when it was never served from cache. | [optional]
**stale** | Option<**bool**> | True when Google's daily API quota was exhausted and this is the last successful fetch, not a live read. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


