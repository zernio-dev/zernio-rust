# GetEventsOverview200ResponseSitesInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**site_id** | Option<**String**> |  | [optional]
**profile_id** | Option<**String**> | The profile the site belongs to. | [optional]
**hits_today** | Option<**i32**> | Hits today. | [optional]
**last_active_on** | Option<[**String**](String.md)> | The last day in the past 7 with a hit. `null` when none. | [optional]
**event_names_last_week** | Option<**Vec<String>**> | Each event name people (not bots) sent the site in the last 7 days, sorted. Names the site sends that are neither standard nor in its `customEvents` are left out. | [optional]
**totals** | Option<[**models::GetEventsOverview200ResponseSitesInnerTotals**](GetEventsOverview200ResponseSitesInnerTotals.md)> |  | [optional]
**sends_nowhere** | Option<**bool**> | Whether no forwarding rule of the profile to an ad platform uses the site (its own events, or server events its visits complete) and its tag fires no ad pixel in the browser. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


