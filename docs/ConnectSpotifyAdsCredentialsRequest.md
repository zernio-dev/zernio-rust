# ConnectSpotifyAdsCredentialsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**access_token** | **String** | The Conversions API access token generated for this connection in Spotify Ads Manager. Not the Ads API OAuth token. | 
**spotify_connection_id** | **uuid::Uuid** | The Connection ID from View Conversions API Instructions in Spotify Ads Manager, a UUID. | 
**name** | Option<**String**> | Optional display name for the connection. | [optional]
**profile_id** | **String** | Your Zernio profile ID | 
**state** | Option<**String**> | Optional state passthrough for the connect flow. | [optional]
**redirect_url** | Option<**String**> | Optional URL to redirect to after a successful connection, echoed back as redirectUrl. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


