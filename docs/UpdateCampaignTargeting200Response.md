# UpdateCampaignTargeting200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**campaign_id** | Option<**String**> |  | [optional]
**ad_group_id** | Option<**String**> | Demand Gen only: the ad group that received the locations and languages. | [optional]
**updated** | Option<**Vec<Updated>**> | Which targeting fields were applied. (enum: devices, locations, excludedLocations, languages, locationTargetingType, audienceInclude, audienceExclude, audienceMode) | [optional]
**audience_include** | Option<**Vec<String>**> | User list ids the campaign includes, read back from Google after the edit. | [optional]
**audience_exclude** | Option<**Vec<String>**> | User list ids the campaign excludes, read back from Google after the edit. | [optional]
**audience_mode** | Option<**AudienceMode**> | The audience mode read back from Google after the edit. (enum: observation, targeting, ) | [optional]
**location_targeting_type** | Option<**LocationTargetingType**> | The value read back from Google after the edit. (enum: presence, presence_or_interest, ) | [optional]
**devices** | Option<[**Vec<models::UpdateCampaignTargeting200ResponseDevicesInner>**](UpdateCampaignTargeting200ResponseDevicesInner.md)> |  | [optional]
**locations** | Option<[**Vec<models::UpdateCampaignTargeting200ResponseLocationsInner>**](UpdateCampaignTargeting200ResponseLocationsInner.md)> |  | [optional]
**excluded_locations** | Option<[**Vec<models::UpdateCampaignTargeting200ResponseExcludedLocationsInner>**](UpdateCampaignTargeting200ResponseExcludedLocationsInner.md)> | The negative (excluded) location criteria read back after the edit, same item shape as `locations`. | [optional]
**languages** | Option<[**Vec<models::UpdateCampaignTargeting200ResponseLanguagesInner>**](UpdateCampaignTargeting200ResponseLanguagesInner.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


