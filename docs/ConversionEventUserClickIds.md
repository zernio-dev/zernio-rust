# ConversionEventUserClickIds

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**fbc** | Option<**String**> | Meta click ID (from fbclid URL param). | [optional]
**fbp** | Option<**String**> | Meta browser ID (_fbp cookie). | [optional]
**gclid** | Option<**String**> | Google click ID (from gclid URL param). | [optional]
**gbraid** | Option<**String**> | Google iOS 14.5+ app attribution ID. | [optional]
**wbraid** | Option<**String**> | Google iOS 14.5+ web-to-app attribution ID. | [optional]
**li_fat_id** | Option<**String**> | LinkedIn first-party ad tracking click ID. Captured by parsing `li_fat_id` from landing-page URLs after the advertiser enables enhanced conversion tracking on the LinkedIn Insight Tag. Sent to LinkedIn as the LINKEDIN_FIRST_PARTY_ADS_TRACKING_UUID userId. Opaque token, not hashed.  | [optional]
**ttclid** | Option<**String**> | TikTok click ID (the `ttclid` URL param TikTok adds to ad clicks). Sent to TikTok pixel destinations as `user.ttclid`, not hashed. | [optional]
**ttp** | Option<**String**> | TikTok Pixel browser id (the `_ttp` cookie). Sent to TikTok pixel destinations as `user.ttp`, not hashed. Offline Event Sets match on email and phone only. | [optional]
**epik** | Option<**String**> | Pinterest click ID (the `epik` URL param or `_epik` cookie). Sent to Pinterest as `click_id`, not hashed. | [optional]
**rdt_cid** | Option<**String**> | Reddit click ID (the `rdt_cid` URL param Reddit adds to ad clicks). Sent to Reddit as `click_id`, not hashed. | [optional]
**rdt_uuid** | Option<**String**> | Reddit Pixel browser id (the `_rdt_uuid` first-party cookie). Sent to Reddit as `user.uuid`, not hashed. | [optional]
**aleid** | Option<**String**> | Axon (AppLovin) click id (the `aleid` URL param Axon adds to ad clicks, kept by its pixel in the `_axeid` cookie). Sent to Axon as `user_data.aleid`, not hashed. | [optional]
**alart** | Option<**String**> | Axon (AppLovin) attribution token (the `alart` URL param, `_axart` cookie). Sent to Axon as `user_data.alart`, not hashed. | [optional]
**axwrt** | Option<**String**> | Axon Pixel browser id (the `_axwrt` cookie). Sent to Axon as `user_data.axwrt`, not hashed. | [optional]
**twclid** | Option<**String**> | X click ID (the `twclid` URL param X adds to ad clicks). Sent to X as a `twclid` identifier, not hashed. | [optional]
**msclkid** | Option<**String**> | Microsoft Advertising click ID (the `msclkid` URL param Microsoft adds to ad clicks). Sent to Microsoft as `MicrosoftClickId` (offline goals) or `userData.msclkid` (UET tags), not hashed. | [optional]
**sccid** | Option<**String**> | Snapchat click ID (the `ScCid` URL param Snap adds to ad clicks). Sent to Snapchat as `sc_click_id`, not hashed. | [optional]
**scid** | Option<**String**> | Snap Pixel browser id (the `_scid` cookie). Sent to Snapchat as `sc_cookie1`, not hashed. | [optional]
**tblci** | Option<**String**> | Taboola click ID (the `tblci` URL param Taboola adds to ad clicks with its `{click_id}` macro). Sent to Taboola as `click-id`, not hashed. | [optional]
**ob_click_id** | Option<**String**> | Outbrain click ID (the `ob_click_id` URL param, filled by the `{{ob_click_id}}` macro you add to the campaign's Track box). Sent to Outbrain as `ob_click_id`, not hashed. | [optional]
**qclid** | Option<**String**> | Quora click ID (the `qclid` URL param Quora adds to ad clicks, which the Quora pixel keeps in the `quora_qclid` cookie). Sent to Quora Ads as `click_id`, and required there. | [optional]
**ndclid** | Option<**String**> | Nextdoor click ID (the `ndclid` URL param Nextdoor adds to ad clicks). Sent to Nextdoor Ads as `customer.click_id`, not hashed. | [optional]
**irclickid** | Option<**String**> | Impact partner click id (the `irclickid` URL param Impact adds to partner links). Sent to Impact as `ClickId`. | [optional]
**awc** | Option<**String**> | Awin click id (the `awc` URL param Awin adds to publisher links). Sent to Awin as the order's `awc`. | [optional]
**dclid** | Option<**String**> | Campaign Manager 360 / Display & Video 360 click ID (the `dclid` URL param). Sent to Floodlight as is. | [optional]
**tdid** | Option<**String**> | The Trade Desk browser id (TDID) from a TTD cookie sync. Sent to The Trade Desk as `adid` of type `TDID`. | [optional]
**adct** | Option<**String**> | AdRoll click ID (the `adct` URL param AdRoll adds to ad clicks). Sent to AdRoll as `identifiers.adct`, not hashed. | [optional]
**adroll_fpc** | Option<**String**> | AdRoll first-party cookie (the `__adroll_fpc` cookie the AdRoll Pixel sets). Sent to AdRoll as `identifiers.first_party_cookie`, not hashed. | [optional]
**uid2** | Option<**String**> | A raw UID2 for the person, from your UID2 integration. Sent to The Trade Desk as `adid` of type `UID2`. | [optional]
**uid2_token** | Option<**String**> | A UID2 token (encrypted, from the UID2 SDK on your site). Sent to The Trade Desk as `uid2_token`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


