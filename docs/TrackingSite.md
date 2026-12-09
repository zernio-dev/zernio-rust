# TrackingSite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**profile_id** | Option<**String**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**status** | Option<**Status**> | `paused` while the workspace is over its free website events for the month with no payment method: the site records nothing until one is added. (enum: active, paused, removing) | [optional]
**install** | Option<[**models::TrackingSiteInstall**](TrackingSiteInstall.md)> |  | [optional]
**store_orders** | Option<**bool**> | True when the store's orders reach Zernio from the store itself, so website purchases are forwarded but not counted twice. | [optional]
**site_key** | Option<**String**> | Public key that names the site in the snippet, such as `zs_...`. | [optional]
**domains** | Option<**Vec<String>**> |  | [optional]
**custom_hostname** | Option<[**models::TrackingSiteCustomHostname**](TrackingSiteCustomHostname.md)> |  | [optional]
**proxy** | Option<[**models::TrackingSiteProxy**](TrackingSiteProxy.md)> |  | [optional]
**google_tag_ids** | Option<**Vec<String>**> | The site's own Google tags (Tag Manager, GA4, Google Ads) its own-domain path relays to Google, so they load and measure from the site's domain. | [optional]
**consent_mode** | Option<[**models::TrackingSiteConsentMode**](TrackingSiteConsentMode.md)> |  | [optional]
**destinations_mode** | Option<**DestinationsMode**> | `auto`: the profile's ad accounts get a forwarding rule for the site's conversions when it is set up. `manual`: only the forwarding rules you create. (enum: auto, manual) | [optional]
**conversion_value** | Option<**ConversionValue**> | Which amount a purchase carries as its conversion value. (enum: revenue, profit) | [optional]
**custom_events** | Option<[**Vec<models::TrackingSiteCustomEventsInner>**](TrackingSiteCustomEventsInner.md)> | The site's own event names, each recorded as `as` and, when `conversion` is true, stored and forwarded as a conversion. | [optional]
**capture_leads** | Option<**bool**> | A submitted form with an email or phone becomes a lead, besides its Lead conversion. | [optional]
**capture_widgets** | Option<**bool**> | The tag turns a booking or form submission in an embedded widget (Calendly, Cal.com, HubSpot, Typeform, Jotform) into a `Schedule` or `Lead`. | [optional]
**links_only** | Option<**bool**> | The site only uses Zernio tracking links and needs no tag: its install is not checked and setup reminders stop. | [optional]
**pixels** | Option<[**Vec<models::TrackingSitePixel>**](TrackingSitePixel.md)> | The ad pixels the tag loads itself. In the EEA, UK and Switzerland none loads before the visitor accepts on the site's consent banner; elsewhere `consentMode` decides. | [optional]
**consent_mode_bridge** | Option<**bool**> | The tag writes the answer on the site's consent banner into Google Consent Mode v2: denied by default in the EEA, UK and Switzerland, then updated. On for sites created from November 2026. | [optional]
**checks** | Option<[**Vec<models::TrackingSiteChecksInner>**](TrackingSiteChecksInner.md)> | One per setup step: `script` for the install, then one per ad account the site sends to, keyed by its platform and ids. | [optional]
**setup** | Option<[**models::TrackingSiteSetup**](TrackingSiteSetup.md)> |  | [optional]
**tracking_status** | Option<**TrackingStatus**> | Whether the site's conversions reach an ad account. The first that applies:  - `tag_not_installed`: the tag has not been seen on the site yet (its `script` check has not passed). - `ready`: the tag was seen, and a forwarding rule sends the site's website events to an ad account on its profile. - `choose_ad_account`: one ad network has several ad accounts on the profile and none is linked: choose the one that gets the conversions. - `no_ad_account_linked`: the tag was seen, but no forwarding rule sends the site's events to an ad account.  Null for a live site Zernio has not evaluated yet (every site is evaluated at least hourly). `tracking_site.status_changed` fires when it changes.  (enum: tag_not_installed, ready, choose_ad_account, no_ad_account_linked, ) | [optional]
**tracking_status_detail** | Option<**String**> | `trackingStatus` in a sentence, with what to do next. | [optional]
**created_at** | Option<**String**> |  | [optional]
**updated_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


