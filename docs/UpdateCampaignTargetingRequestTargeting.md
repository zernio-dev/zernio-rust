# UpdateCampaignTargetingRequestTargeting

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**devices** | Option<[**Vec<models::UpdateCampaignTargetingRequestTargetingDevicesInner>**](UpdateCampaignTargetingRequestTargetingDevicesInner.md)> | Devices to include. Devices not listed become excluded (negative) criteria, same contract as the existing devices-only edit. | [optional]
**locations** | Option<[**models::UpdateCampaignTargetingRequestTargetingLocations**](UpdateCampaignTargetingRequestTargetingLocations.md)> |  | [optional]
**languages** | Option<**Vec<String>**> | Google's language codes (ISO 639-1, plus variants such as `zh_CN`), e.g. [\"en\", \"de\"]. | [optional]
**excluded_locations** | Option<[**models::UpdateCampaignTargetingRequestTargetingExcludedLocations**](UpdateCampaignTargetingRequestTargetingExcludedLocations.md)> |  | [optional]
**location_targeting_type** | Option<[**models::GoogleLocationTargetingType**](GoogleLocationTargetingType.md)> |  | [optional]
**audience_include** | Option<**Vec<String>**> | Google Ads user list ids the campaign includes. Replaces the included set; [] or null clears it. | [optional]
**audience_exclude** | Option<**Vec<String>**> | Google Ads user list ids the campaign excludes. Replaces the excluded set; [] or null clears it. | [optional]
**audience_mode** | Option<**AudienceMode**> | How every included list on the campaign acts: observation (bid only) or targeting (restricts the campaign to its lists). Left out with included lists: the campaign keeps its mode, or gets observation when it has none. (enum: observation, targeting) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


