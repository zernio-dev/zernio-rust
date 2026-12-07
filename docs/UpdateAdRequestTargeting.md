# UpdateAdRequestTargeting

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**keywords** | Option<[**Vec<models::UpdateAdRequestTargetingKeywordsInner>**](UpdateAdRequestTargetingKeywordsInner.md)> | Google only. The FULL desired set of positive keywords for the entire ad group. Omit to leave positives unchanged; [] removes all positives. Negatives are independent.  - Entries are strings (BROAD) or { text, matchType } with matchType exact | phrase | broad. An omitted matchType also defaults to BROAD. - Matching case-insensitive text AND match type keeps the existing criterion ID, status, bid overrides, labels and history, with no mutation. - A changed text or match type uses remove/create, without carrying over the old criterion's attributes or history.  See Google keyword replacement above for an EXACT-to-BROAD example. Mirrored to GET /v1/ads/keywords immediately.  | [optional]
**negative_keywords** | Option<[**Vec<models::UpdateAdRequestTargetingKeywordsInner>**](UpdateAdRequestTargetingKeywordsInner.md)> | Google only. The FULL desired set of negative keywords for the entire ad group, independent of positives.  - Omit to leave negatives unchanged; [] removes all negatives. - Same text/match-type identity and preservation contract as keywords above. - Strings and objects without matchType default to BROAD, so resending an EXACT or PHRASE negative as a bare string requests a different criterion. - Campaign negatives are separate: manage them with /v1/ads/campaigns/{campaignId}/negative-keywords.  | [optional]
**devices** | Option<[**Vec<models::UpdateAdRequestTargetingDevicesInner>**](UpdateAdRequestTargetingDevicesInner.md)> | Google only. The FULL new set of device bid modifiers for the campaign. Entries are a device name alone (targeted, bid modifier reset to 1) or { device, bidModifier }.  - A supported device you leave out is switched off, written as a bid modifier of 0. Google never removes a device criterion, so an excluded device reads back as bidModifier 0 rather than disappearing. - A set that switches every device off returns 422. - Devices depend on the channel: Search campaigns have MOBILE, DESKTOP and TABLET; Display campaigns also have CONNECTED_TV. Sending a device the campaign does not carry returns 422.  | [optional]
**age_min** | Option<**i32**> |  | [optional]
**age_max** | Option<**i32**> |  | [optional]
**countries** | Option<**Vec<String>**> | ISO 3166-1 alpha-2 codes. On Google this is the FULL new country set for the campaign (same contract as `locations`); on LinkedIn it replaces the campaign's geo criteria. | [optional]
**locations** | Option<[**models::UpdateAdRequestTargetingLocations**](UpdateAdRequestTargetingLocations.md)> |  | [optional]
**languages** | Option<**Vec<String>**> | Google only. The FULL new language set for the campaign, as Google language codes (ISO 639-1, plus variants such as `zh_CN`). An unknown code returns 400. | [optional]
**interests** | Option<[**Vec<models::UpdateAdRequestTargetingInterestsInner>**](UpdateAdRequestTargetingInterestsInner.md)> | Interests from GET /v1/ads/targeting/search, as `{ id, name? }` or a bare id. Empty or null clears them. A malformed entry returns 400. | [optional]
**behaviors** | Option<[**Vec<models::UpdateAdRequestTargetingInterestsInner>**](UpdateAdRequestTargetingInterestsInner.md)> | Behaviors from GET /v1/ads/targeting/search, as `{ id, name? }` or a bare id. Empty or null clears them. A malformed entry returns 400. | [optional]
**advantage_audience** | Option<[**models::UpdateAdRequestTargetingAdvantageAudience**](UpdateAdRequestTargetingAdvantageAudience.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


