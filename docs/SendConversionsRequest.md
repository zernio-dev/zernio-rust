# SendConversionsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** | SocialAccount ID (metaads, googleads, linkedinads, tiktokads, openaiads, pinterestads, or redditads). For Messenger events (`actionSource` `business_messaging` with `messaging.channel` `messenger`), the connected Facebook Page account instead, with the Page dataset from `POST /v1/facebook/dataset` as `destinationId`. | 
**destination_id** | **String** | Platform destination identifier. For Meta, the pixel/dataset ID. For Google, the conversion action resource name. For LinkedIn, the conversion rule ID or full `urn:lla:llaPartnerConversion:{id}` URN. For OpenAI Ads, the pixel wire id. For Pinterest, the numeric ad account id. For Reddit, the pixel id (`a2_...`).  | 
**events** | [**Vec<models::ConversionEvent>**](ConversionEvent.md) |  | 
**test_code** | Option<**String**> | Test event code. Send it at the request root, never inside an event. A root-level `test_event_code` (Meta's own name) is accepted as an alias and must be a non-empty string; sending both with different values is a 400.  - Meta: sent as `test_event_code`. Events show in Events Manager's Test Events tab for the pixel whose current test code matches (Meta rotates the code, so copy it again from that tab). Meta still processes them like any other event, so remove it in production. - Pinterest: any value sends the batch with `test=true` (validated, not recorded). - Reddit: sent as `test_id`, so the events show in the pixel's test view. - Google, LinkedIn and OpenAI Ads: ignored.  | [optional]
**consent** | Option<[**models::EventConsent**](EventConsent.md)> | Every event's consent, unless the event sets its own. For visitors in the EEA, UK and CH it decides whether the destination gets the event at all, as described under Consent on `POST /v1/events`; events left out are listed in `drops`.  How the platforms read the signals of the events they get:  - **Google:** sent as the request's consent. Google does not use EEA, UK or CH conversions without `adUserData: GRANTED`. - **Meta:** any `DENIED` flag enables Limited Data Use on the events (data_processing_options [\"LDU\"] with geolocation, country 0 / state 0). LDU applies to US state privacy laws, not to the EEA, UK or CH. - **Reddit:** `adUserData: DENIED` drops every user field from the events. - **LinkedIn:** the signals are not sent; LinkedIn matches only members who allow it in their own LinkedIn settings.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


