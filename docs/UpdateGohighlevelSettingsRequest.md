# UpdateGohighlevelSettingsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**relay_conversions** | Option<**bool**> | Relay LeadConnector CRM events (new contacts, won opportunities, appointments, paid invoices and orders) as conversions with `source` `gohighlevel`. | [optional]
**write_back_attribution** | Option<**bool**> | Write each relayed conversion onto the `Zernio Conversions` custom field of the LeadConnector contact. | [optional]
**report_to_ads** | Option<**bool**> | Also forward relayed conversions to the profile's ad platform destinations. Off stores them only. | [optional]
**sync_contacts** | Option<**bool**> | Match inbox contacts to LeadConnector contacts (phone, then email) and create the ones that do not exist. | [optional]
**log_messages** | Option<**bool**> | Log inbox messages from every channel on the matched LeadConnector contact, one note per channel and UTC day. | [optional]
**log_delivery_status** | Option<**bool**> | Mark sent, delivered, read and failed on logged outgoing messages. | [optional]
**sync_ad_leads** | Option<**bool**> | Create or update a LeadConnector contact for every lead from the profile's ad network lead forms (Meta, TikTok, LinkedIn, Google), tagged with the network, campaign and form. | [optional]
**mirror_conversations** | Option<**bool**> | Put Telegram, LINE, WeChat, iMessage and RCS messages into the contact's Conversations thread under the Zernio channel, so a LeadConnector user reads and answers them there. Off logs them as notes. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


