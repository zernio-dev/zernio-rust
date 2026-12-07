# GetEventsOverview200ResponsePlatformsInnerDroppedToday

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**consent_denied** | Option<**i32**> | The visitor denied a consent signal the platform needs. | [optional]
**consent_missing** | Option<**i32**> | A visitor in the EEA, UK or CH with no consent given. | [optional]
**click_expired** | Option<**i32**> | Google: the ad click is older than the conversion action's click-through window. | [optional]
**braid_one_per_click** | Option<**i32**> | Google: a gbraid or wbraid was the only click id, and the action counts one conversion per click, which takes neither. | [optional]
**invalid** | Option<**i32**> | Refused before sending as invalid (also counted in `failedToday`). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


