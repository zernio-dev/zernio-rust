# UpdateTrackingSiteRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**pixels** | Option<[**Vec<models::TrackingSitePixel>**](TrackingSitePixel.md)> | The ad pixels the tag loads once consent allows, up to 20, one Microsoft UET tag at most. `null` or `[]` removes them. | [optional]
**consent_mode_bridge** | Option<**bool**> | Write the site's consent banner into Google Consent Mode v2: a denied default in the EEA, UK and Switzerland where the page sets none, then each update. | [optional]
**domains** | Option<**Vec<String>**> | Hosts allowed to send events, such as `brand.com`. Events from any other origin are dropped. | [optional]
**consent_mode** | Option<[**models::TrackingSiteConsentMode**](TrackingSiteConsentMode.md)> |  | [optional]
**destinations_mode** | Option<**DestinationsMode**> | `auto`: the profile's ad accounts get a forwarding rule for the site's conversions when it is set up. `manual`: only the forwarding rules you create. (enum: auto, manual) | [optional]
**conversion_value** | Option<**ConversionValue**> | Which amount a purchase carries as its conversion value. (enum: revenue, profit) | [optional]
**custom_events** | Option<[**Vec<models::UpdateTrackingSiteRequestCustomEventsInner>**](UpdateTrackingSiteRequestCustomEventsInner.md)> | Up to 50, names unique ignoring case. `null` or `[]` removes them. | [optional]
**capture_leads** | Option<**bool**> | Turn a submitted form with an email or phone into a lead, besides its Lead conversion. | [optional]
**capture_widgets** | Option<**bool**> | Turn a booking or form submission in an embedded widget (Calendly, Cal.com, HubSpot, Typeform, Jotform) into a `Schedule` or `Lead`. | [optional]
**links_only** | Option<**bool**> | The site only uses Zernio tracking links and needs no tag: stops the install check and setup reminders. `false` waits for the tag again. | [optional]
**custom_hostname** | Option<**String**> | A subdomain of one of the site's domains, never the domain itself. `null` removes it. | [optional]
**proxy_path** | Option<**String**> | The path your server forwards to the collector, such as `/zt`. `null` removes it. | [optional]
**google_tag_ids** | Option<**Vec<String>**> | Google tag ids such as `GTM-XXXXXXX`, `G-XXXXXXXXXX` or `AW-XXXXXXXXXX`, up to 10. `null` or `[]` removes them. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


