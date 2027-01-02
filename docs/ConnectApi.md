# \ConnectApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_org_connection_mailbox**](ConnectApi.md#add_org_connection_mailbox) | **POST** /v1/org-connections/{orgConnectionId}/mailboxes | Add a mailbox from an organization connection
[**assign_google_business_location**](ConnectApi.md#assign_google_business_location) | **POST** /v1/accounts/{accountId}/gmb-locations/assign | Assign Google Business Profile location to another profile
[**complete_meta_ads_business_login**](ConnectApi.md#complete_meta_ads_business_login) | **GET** /v1/connect/meta-ads/callback | Complete Meta business login
[**complete_telegram_connect**](ConnectApi.md#complete_telegram_connect) | **PATCH** /v1/connect/telegram | Check Telegram status
[**complete_whats_app_phone_selection**](ConnectApi.md#complete_whats_app_phone_selection) | **POST** /v1/connect/whatsapp/select-phone-number | Complete number selection
[**configure_tik_tok_ads_brand_identity**](ConnectApi.md#configure_tik_tok_ads_brand_identity) | **PATCH** /v1/connect/tiktok-ads | Set TikTok brand identity
[**connect_ad_roll_ads_credentials**](ConnectApi.md#connect_ad_roll_ads_credentials) | **POST** /v1/connect/adroll-ads/credentials | Connect AdRoll conversions
[**connect_ads**](ConnectApi.md#connect_ads) | **GET** /v1/connect/{platform}/ads | Connect ads for a platform
[**connect_app_lovin_ads_credentials**](ConnectApi.md#connect_app_lovin_ads_credentials) | **POST** /v1/connect/applovin-ads/credentials | Connect an AppLovin account (not available yet)
[**connect_attentive_credentials**](ConnectApi.md#connect_attentive_credentials) | **POST** /v1/connect/attentive/credentials | Connect an Attentive company
[**connect_awin_credentials**](ConnectApi.md#connect_awin_credentials) | **POST** /v1/connect/awin/credentials | Connect an Awin advertiser
[**connect_bluesky_credentials**](ConnectApi.md#connect_bluesky_credentials) | **POST** /v1/connect/bluesky/credentials | Connect Bluesky account
[**connect_chargebee_credentials**](ConnectApi.md#connect_chargebee_credentials) | **POST** /v1/connect/chargebee/credentials | Connect a Chargebee site
[**connect_criteo_ads_credentials**](ConnectApi.md#connect_criteo_ads_credentials) | **POST** /v1/connect/criteo-ads/credentials | Connect a Criteo partner
[**connect_custom_endpoint_credentials**](ConnectApi.md#connect_custom_endpoint_credentials) | **POST** /v1/connect/custom-endpoint/credentials | Connect a custom endpoint
[**connect_discord_channel**](ConnectApi.md#connect_discord_channel) | **POST** /v1/connect/discord | Connect a Discord channel
[**connect_impact_credentials**](ConnectApi.md#connect_impact_credentials) | **POST** /v1/connect/impact/credentials | Connect an Impact program
[**connect_klaviyo_credentials**](ConnectApi.md#connect_klaviyo_credentials) | **POST** /v1/connect/klaviyo/credentials | Connect a Klaviyo account
[**connect_line_credentials**](ConnectApi.md#connect_line_credentials) | **POST** /v1/connect/line/credentials | Connect LINE Official Account
[**connect_mailchimp_credentials**](ConnectApi.md#connect_mailchimp_credentials) | **POST** /v1/connect/mailchimp/credentials | Connect a Mailchimp account
[**connect_nextdoor_ads_credentials**](ConnectApi.md#connect_nextdoor_ads_credentials) | **POST** /v1/connect/nextdoor-ads/credentials | Connect Nextdoor Ads conversions
[**connect_open_ai_ads_credentials**](ConnectApi.md#connect_open_ai_ads_credentials) | **POST** /v1/connect/openai-ads/credentials | Connect an OpenAI Ads account
[**connect_outbrain_ads_credentials**](ConnectApi.md#connect_outbrain_ads_credentials) | **POST** /v1/connect/outbrain-ads/credentials | Connect an Outbrain marketer
[**connect_paddle_credentials**](ConnectApi.md#connect_paddle_credentials) | **POST** /v1/connect/paddle/credentials | Connect a Paddle account
[**connect_quora_ads_credentials**](ConnectApi.md#connect_quora_ads_credentials) | **POST** /v1/connect/quora-ads/credentials | Connect Quora Ads conversions
[**connect_shopify_with_token**](ConnectApi.md#connect_shopify_with_token) | **POST** /v1/connect/shopify/token | Connect a Shopify store with a custom-app Admin token
[**connect_slack_channel**](ConnectApi.md#connect_slack_channel) | **POST** /v1/connect/slack | Connect a Slack channel
[**connect_snapchat_ads_credentials**](ConnectApi.md#connect_snapchat_ads_credentials) | **POST** /v1/connect/snapchat-ads/credentials | Connect a Snapchat Ads pixel
[**connect_spotify_ads_credentials**](ConnectApi.md#connect_spotify_ads_credentials) | **POST** /v1/connect/spotify-ads/credentials | Connect Spotify Ads conversions
[**connect_taboola_ads_credentials**](ConnectApi.md#connect_taboola_ads_credentials) | **POST** /v1/connect/taboola-ads/credentials | Connect a Taboola account
[**connect_trade_desk_ads_credentials**](ConnectApi.md#connect_trade_desk_ads_credentials) | **POST** /v1/connect/tradedesk-ads/credentials | Connect a Trade Desk tracking tag
[**connect_trade_desk_ads_partner**](ConnectApi.md#connect_trade_desk_ads_partner) | **POST** /v1/connect/tradedesk-ads/partner | Connect a Trade Desk partner for ads management
[**connect_webflow_with_site_token**](ConnectApi.md#connect_webflow_with_site_token) | **POST** /v1/connect/webflow/token | Connect Webflow with a site API token
[**connect_wechat_credentials**](ConnectApi.md#connect_wechat_credentials) | **POST** /v1/connect/wechat/credentials | Connect WeChat Official Account
[**connect_whats_app_credentials**](ConnectApi.md#connect_whats_app_credentials) | **POST** /v1/connect/whatsapp/credentials | Connect WhatsApp via credentials
[**connect_whats_app_embedded_signup**](ConnectApi.md#connect_whats_app_embedded_signup) | **POST** /v1/connect/whatsapp/embedded-signup | Connect WhatsApp from Embedded Signup
[**connect_whop_ads_credentials**](ConnectApi.md#connect_whop_ads_credentials) | **POST** /v1/connect/whop-ads/credentials | Connect a Whop account
[**connect_word_press_with_application_password**](ConnectApi.md#connect_word_press_with_application_password) | **POST** /v1/connect/wordpress/token | Connect self-hosted WordPress with an application password
[**create_connect_custom_domain**](ConnectApi.md#create_connect_custom_domain) | **POST** /v1/connect/custom-domains | Add a custom domain
[**create_google_business_location**](ConnectApi.md#create_google_business_location) | **POST** /v1/accounts/{accountId}/gmb-locations | Create Google Business Profile location
[**create_google_org_connection**](ConnectApi.md#create_google_org_connection) | **POST** /v1/connect/google/org | Start a Google Workspace organization connection
[**create_microsoft_org_connection**](ConnectApi.md#create_microsoft_org_connection) | **POST** /v1/connect/microsoft/org | Start a Microsoft 365 organization connection
[**create_o_auth_app**](ConnectApi.md#create_o_auth_app) | **POST** /v1/connect/oauth-apps | Add an OAuth app
[**create_pinterest_board**](ConnectApi.md#create_pinterest_board) | **POST** /v1/accounts/{accountId}/pinterest-boards | Create Pinterest board
[**create_platform_invite**](ConnectApi.md#create_platform_invite) | **POST** /v1/platform-invites | Create a connect link
[**create_youtube_playlist**](ConnectApi.md#create_youtube_playlist) | **POST** /v1/accounts/{accountId}/youtube-playlists | Create YouTube playlist
[**delete_connect_custom_domain**](ConnectApi.md#delete_connect_custom_domain) | **DELETE** /v1/connect/custom-domains/{domainId} | Remove a custom domain
[**delete_o_auth_app**](ConnectApi.md#delete_o_auth_app) | **DELETE** /v1/connect/oauth-apps/{appId} | Remove an OAuth app
[**delete_org_connection**](ConnectApi.md#delete_org_connection) | **DELETE** /v1/org-connections/{orgConnectionId} | Delete an organization connection
[**get_amazon_ads_connect_url**](ConnectApi.md#get_amazon_ads_connect_url) | **GET** /v1/connect/amazonads | Get Amazon Ads OAuth connect URL
[**get_campaign_manager_connect_url**](ConnectApi.md#get_campaign_manager_connect_url) | **GET** /v1/connect/campaignmanager360 | Get Campaign Manager 360 OAuth connect URL
[**get_connect_custom_domain**](ConnectApi.md#get_connect_custom_domain) | **GET** /v1/connect/custom-domains/{domainId} | Get a custom domain
[**get_connect_handoff**](ConnectApi.md#get_connect_handoff) | **GET** /v1/connect/handoffs/{handoffId} | Get a phone handoff
[**get_connect_url**](ConnectApi.md#get_connect_url) | **GET** /v1/connect/{platform} | Get OAuth connect URL
[**get_connect_welcome_screen**](ConnectApi.md#get_connect_welcome_screen) | **GET** /v1/connect/welcome-screen | Get the saved welcome screen
[**get_email_connect_url**](ConnectApi.md#get_email_connect_url) | **GET** /v1/connect/email | Get a hosted link to connect any mailbox
[**get_facebook_pages**](ConnectApi.md#get_facebook_pages) | **GET** /v1/accounts/{accountId}/facebook-page | List Facebook pages
[**get_gmb_locations**](ConnectApi.md#get_gmb_locations) | **GET** /v1/accounts/{accountId}/gmb-locations | List Google Business Profile locations
[**get_gohighlevel_connect_url**](ConnectApi.md#get_gohighlevel_connect_url) | **GET** /v1/connect/gohighlevel | Get LeadConnector OAuth connect URL
[**get_google_analytics_connect_url**](ConnectApi.md#get_google_analytics_connect_url) | **GET** /v1/connect/googleanalytics | Get Google Analytics OAuth connect URL
[**get_google_search_console_connect_url**](ConnectApi.md#get_google_search_console_connect_url) | **GET** /v1/connect/googlesearchconsole | Get Google Search Console OAuth connect URL
[**get_hub_spot_connect_url**](ConnectApi.md#get_hub_spot_connect_url) | **GET** /v1/connect/hubspot | Get HubSpot OAuth connect URL
[**get_linked_in_organizations**](ConnectApi.md#get_linked_in_organizations) | **GET** /v1/accounts/{accountId}/linkedin-organizations | List LinkedIn orgs
[**get_o_auth_app**](ConnectApi.md#get_o_auth_app) | **GET** /v1/connect/oauth-apps/{appId} | Get an OAuth app
[**get_org_connection**](ConnectApi.md#get_org_connection) | **GET** /v1/org-connections/{orgConnectionId} | Get an organization connection
[**get_page_webhook_subscription**](ConnectApi.md#get_page_webhook_subscription) | **GET** /v1/accounts/{accountId}/webhook-subscription | Read an account's webhook subscription
[**get_pending_o_auth_data**](ConnectApi.md#get_pending_o_auth_data) | **GET** /v1/connect/pending-data | Get pending OAuth data
[**get_pinterest_boards**](ConnectApi.md#get_pinterest_boards) | **GET** /v1/accounts/{accountId}/pinterest-boards | List Pinterest boards
[**get_reddit_flairs**](ConnectApi.md#get_reddit_flairs) | **GET** /v1/accounts/{accountId}/reddit-flairs | List subreddit flairs
[**get_reddit_subreddits**](ConnectApi.md#get_reddit_subreddits) | **GET** /v1/accounts/{accountId}/reddit-subreddits | List Reddit subreddits
[**get_salesforce_connect_url**](ConnectApi.md#get_salesforce_connect_url) | **GET** /v1/connect/salesforce | Get Salesforce OAuth connect URL
[**get_shopify_connect_url**](ConnectApi.md#get_shopify_connect_url) | **GET** /v1/connect/shopify | Get Shopify OAuth connect URL
[**get_stripe_connect_url**](ConnectApi.md#get_stripe_connect_url) | **GET** /v1/connect/stripe | Get Stripe connect URL
[**get_subreddit_rules**](ConnectApi.md#get_subreddit_rules) | **GET** /v1/accounts/{accountId}/reddit-subreddits/{subreddit}/rules | Get subreddit rules
[**get_telegram_connect_status**](ConnectApi.md#get_telegram_connect_status) | **GET** /v1/connect/telegram | Generate Telegram code
[**get_webflow_connect_url**](ConnectApi.md#get_webflow_connect_url) | **GET** /v1/connect/webflow | Get Webflow OAuth URL
[**get_wechat_connect_url**](ConnectApi.md#get_wechat_connect_url) | **GET** /v1/connect/wechat | Get WeChat QR authorization URL
[**get_wechat_ip_whitelist**](ConnectApi.md#get_wechat_ip_whitelist) | **GET** /v1/connect/wechat/ip-whitelist | Get WeChat IP whitelist
[**get_whats_app_sdk_config**](ConnectApi.md#get_whats_app_sdk_config) | **GET** /v1/connect/whatsapp/sdk-config | Get Embedded Signup SDK config
[**get_wix_connect_url**](ConnectApi.md#get_wix_connect_url) | **GET** /v1/connect/wix | Get Wix site install URL
[**get_word_press_auth_url**](ConnectApi.md#get_word_press_auth_url) | **GET** /v1/connect/wordpress | Get WordPress.com OAuth connect URL
[**get_youtube_captions**](ConnectApi.md#get_youtube_captions) | **GET** /v1/accounts/{accountId}/youtube-captions | Get a YouTube video transcript
[**get_youtube_playlists**](ConnectApi.md#get_youtube_playlists) | **GET** /v1/accounts/{accountId}/youtube-playlists | List YouTube playlists
[**handle_o_auth_callback**](ConnectApi.md#handle_o_auth_callback) | **POST** /v1/connect/{platform} | Complete OAuth callback
[**initiate_telegram_connect**](ConnectApi.md#initiate_telegram_connect) | **POST** /v1/connect/telegram | Connect Telegram directly
[**list_campaign_manager_profiles**](ConnectApi.md#list_campaign_manager_profiles) | **GET** /v1/connect/campaignmanager360/profiles | List Campaign Manager 360 profiles for a pending connect
[**list_connect_custom_domains**](ConnectApi.md#list_connect_custom_domains) | **GET** /v1/connect/custom-domains | List the workspace's custom domains
[**list_facebook_pages**](ConnectApi.md#list_facebook_pages) | **GET** /v1/connect/facebook/select-page | List Facebook pages
[**list_google_analytics_properties**](ConnectApi.md#list_google_analytics_properties) | **GET** /v1/connect/googleanalytics/properties | List Google Analytics properties for a pending connect
[**list_google_business_categories**](ConnectApi.md#list_google_business_categories) | **GET** /v1/accounts/{accountId}/gmb-categories | List Google Business Profile categories
[**list_google_business_locations**](ConnectApi.md#list_google_business_locations) | **GET** /v1/connect/googlebusiness/locations | List Google Business Profile locations
[**list_google_search_console_sites**](ConnectApi.md#list_google_search_console_sites) | **GET** /v1/connect/googlesearchconsole/sites | List Search Console sites for a pending connect
[**list_instagram_pages**](ConnectApi.md#list_instagram_pages) | **GET** /v1/connect/instagram/select-account | List Pages with a linked Instagram account
[**list_linked_in_organizations**](ConnectApi.md#list_linked_in_organizations) | **GET** /v1/connect/linkedin/organizations | List LinkedIn orgs
[**list_o_auth_apps**](ConnectApi.md#list_o_auth_apps) | **GET** /v1/connect/oauth-apps | List your OAuth apps
[**list_org_connection_users**](ConnectApi.md#list_org_connection_users) | **GET** /v1/org-connections/{orgConnectionId}/users | List an organization's users
[**list_org_connections**](ConnectApi.md#list_org_connections) | **GET** /v1/org-connections | List organization connections
[**list_pinterest_boards_for_selection**](ConnectApi.md#list_pinterest_boards_for_selection) | **GET** /v1/connect/pinterest/select-board | List Pinterest boards
[**list_slack_channels**](ConnectApi.md#list_slack_channels) | **GET** /v1/connect/slack | List Slack channels for the channel picker
[**list_snapchat_profiles**](ConnectApi.md#list_snapchat_profiles) | **GET** /v1/connect/snapchat/select-profile | List Snapchat profiles
[**list_whats_app_phone_numbers**](ConnectApi.md#list_whats_app_phone_numbers) | **GET** /v1/connect/whatsapp/select-phone-number | List numbers for selection
[**resync_page_webhook_subscription**](ConnectApi.md#resync_page_webhook_subscription) | **POST** /v1/accounts/{accountId}/webhook-subscription | Re-subscribe an account to Zernio's webhooks
[**search_google_business_locations**](ConnectApi.md#search_google_business_locations) | **POST** /v1/accounts/{accountId}/gmb-locations/search | Search existing Google listings
[**select_campaign_manager_profile**](ConnectApi.md#select_campaign_manager_profile) | **POST** /v1/connect/campaignmanager360/select-profile | Connect the chosen Campaign Manager 360 profile
[**select_facebook_page**](ConnectApi.md#select_facebook_page) | **POST** /v1/connect/facebook/select-page | Select Facebook page
[**select_google_analytics_property**](ConnectApi.md#select_google_analytics_property) | **POST** /v1/connect/googleanalytics/select-property | Connect the chosen Google Analytics property
[**select_google_business_location**](ConnectApi.md#select_google_business_location) | **POST** /v1/connect/googlebusiness/select-location | Select Google Business Profile location
[**select_google_search_console_site**](ConnectApi.md#select_google_search_console_site) | **POST** /v1/connect/googlesearchconsole/select-site | Connect the chosen Search Console site
[**select_instagram_account**](ConnectApi.md#select_instagram_account) | **POST** /v1/connect/instagram/select-account | Select the Page whose Instagram account to connect
[**select_linked_in_organization**](ConnectApi.md#select_linked_in_organization) | **POST** /v1/connect/linkedin/select-organization | Select LinkedIn org
[**select_pinterest_board**](ConnectApi.md#select_pinterest_board) | **POST** /v1/connect/pinterest/select-board | Select Pinterest board
[**select_snapchat_profile**](ConnectApi.md#select_snapchat_profile) | **POST** /v1/connect/snapchat/select-profile | Select Snapchat profile
[**set_reddit_post_flair**](ConnectApi.md#set_reddit_post_flair) | **POST** /v1/accounts/{accountId}/reddit-flairs | Set Reddit post flair
[**start_microsoft_admin_consent**](ConnectApi.md#start_microsoft_admin_consent) | **GET** /v1/connect/microsoft/admin-consent | Admin-consent link for a Microsoft tenant
[**test_o_auth_app**](ConnectApi.md#test_o_auth_app) | **POST** /v1/connect/oauth-apps/{appId}/test | Check an OAuth app's keys
[**update_connect_custom_domain**](ConnectApi.md#update_connect_custom_domain) | **PATCH** /v1/connect/custom-domains/{domainId} | Turn a custom domain on or off for connect
[**update_connect_welcome_screen**](ConnectApi.md#update_connect_welcome_screen) | **PUT** /v1/connect/welcome-screen | Save the welcome screen
[**update_facebook_page**](ConnectApi.md#update_facebook_page) | **PUT** /v1/accounts/{accountId}/facebook-page | Update Facebook page
[**update_gmb_location**](ConnectApi.md#update_gmb_location) | **PUT** /v1/accounts/{accountId}/gmb-locations | Update Google Business Profile location
[**update_linked_in_organization**](ConnectApi.md#update_linked_in_organization) | **PUT** /v1/accounts/{accountId}/linkedin-organization | Switch LinkedIn account type
[**update_o_auth_app**](ConnectApi.md#update_o_auth_app) | **PATCH** /v1/connect/oauth-apps/{appId} | Update an OAuth app
[**update_org_connection**](ConnectApi.md#update_org_connection) | **PATCH** /v1/org-connections/{orgConnectionId} | Update an organization connection
[**update_pinterest_boards**](ConnectApi.md#update_pinterest_boards) | **PUT** /v1/accounts/{accountId}/pinterest-boards | Set default Pinterest board
[**update_reddit_subreddits**](ConnectApi.md#update_reddit_subreddits) | **PUT** /v1/accounts/{accountId}/reddit-subreddits | Set default subreddit
[**update_youtube_default_playlist**](ConnectApi.md#update_youtube_default_playlist) | **PUT** /v1/accounts/{accountId}/youtube-playlists | Set default YouTube playlist
[**verify_connect_custom_domain**](ConnectApi.md#verify_connect_custom_domain) | **POST** /v1/connect/custom-domains/{domainId}/verify | Check a custom domain's DNS records now
[**verify_org_connection**](ConnectApi.md#verify_org_connection) | **POST** /v1/org-connections/{orgConnectionId}/verify | Verify an organization connection
[**vote_reddit_thing**](ConnectApi.md#vote_reddit_thing) | **POST** /v1/accounts/{accountId}/reddit-vote | Vote on a Reddit post or comment



## add_org_connection_mailbox

> models::InlineObject3 add_org_connection_mailbox(org_connection_id, add_org_connection_mailbox_request)
Add a mailbox from an organization connection

Adds one mailbox from an active organization connection, with no sign-in from its user. It becomes a `google` or `microsoft` account on the connection's profile and works with every email, calendar, files and contacts endpoint.  `201` for a new account, `200` when the address was already on the profile and now runs on the organization grant. `account.connected` fires. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_connection_id** | **String** |  | [required] |
**add_org_connection_mailbox_request** | [**AddOrgConnectionMailboxRequest**](AddOrgConnectionMailboxRequest.md) |  | [required] |

### Return type

[**models::InlineObject3**](inline_object_3.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## assign_google_business_location

> models::AssignGoogleBusinessLocation200Response assign_google_business_location(account_id, assign_google_business_location_request)
Assign Google Business Profile location to another profile

Connect a Google Business Profile location onto a DIFFERENT profile by reusing the OAuth grant from an already-connected Google Business Profile account, with no browser and no re-authorization.  Built for agencies whose single Google account has manager access to many client locations and who run one profile per client:  1. Connect one location the normal way (browser OAuth). 2. Bulk-assign the rest onto each client's profile via this endpoint.  ### Parameters  - The path `accountId` is a SOURCE connected Google Business Profile account (the token holder). - The body `profileId` is the TARGET profile, which may already hold other locations.  Assigning a location the target profile already holds refreshes that account. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | A source connected Google Business Profile account whose OAuth grant is reused. | [required] |
**assign_google_business_location_request** | [**AssignGoogleBusinessLocationRequest**](AssignGoogleBusinessLocationRequest.md) |  | [required] |

### Return type

[**models::AssignGoogleBusinessLocation200Response**](assignGoogleBusinessLocation_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## complete_meta_ads_business_login

> complete_meta_ads_business_login(state, code, error)
Complete Meta business login

Finishes a Meta business login after the user approves access, connects the Meta ads account and sends them back to your app.  This is the Facebook Login for Business redirect target. Meta supplies the single-use authorization code and the authenticated state returned by connectAds. No bearer token is sent by the browser.  The state expires after 30 minutes and binds the user, profile, Page selection and ad-account scope.  ### Outcomes  - Success reconnects only metaads and redirects to the original redirect_url. - Invalid state returns 400. - Inaccessible profiles or missing ads access cannot connect. - Dashboard logins with several Pages redirect to the Facebook Page picker with an encrypted selectionToken valid for ten minutes. Listing and selecting require the initiating user and current profile access.  No plaintext platform token is returned to the browser. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**state** | **String** | Authenticated state from the initial connectAds response. | [required] |
**code** | Option<**String**> | Single-use authorization code returned by Meta. |  |
**error** | Option<**String**> | Meta authorization error when the user declines the dialog. |  |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## complete_telegram_connect

> models::CompleteTelegramConnect200Response complete_telegram_connect(code)
Check Telegram status

Poll this endpoint to check if a Telegram access code has been used to connect a channel/group. Recommended polling interval: 3 seconds. Status values: pending (waiting for user), connected (channel/group linked), expired (generate a new code). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**code** | **String** | The access code to check status for | [required] |

### Return type

[**models::CompleteTelegramConnect200Response**](completeTelegramConnect_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## complete_whats_app_phone_selection

> models::CompleteWhatsAppPhoneSelection200Response complete_whats_app_phone_selection(complete_whats_app_phone_selection_request, x_connect_token, x_temp_token)
Complete number selection

Bind a specific WhatsApp phone number to the Zernio profile after the user picks one from `listWhatsAppPhoneNumbers`. Exchanges the short-lived OAuth token for a long-lived token, subscribes the WABA to webhooks, and creates the SocialAccount. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**complete_whats_app_phone_selection_request** | [**CompleteWhatsAppPhoneSelectionRequest**](CompleteWhatsAppPhoneSelectionRequest.md) |  | [required] |
**x_connect_token** | Option<**String**> | Alternative auth for API users' end customers |  |
**x_temp_token** | Option<**String**> | The OAuth user token, in place of the tempToken query parameter. Prefer it: a query string is written to request logs along the way. |  |

### Return type

[**models::CompleteWhatsAppPhoneSelection200Response**](completeWhatsAppPhoneSelection_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## configure_tik_tok_ads_brand_identity

> models::ConfigureTikTokAdsBrandIdentity200Response configure_tik_tok_ads_brand_identity(configure_tik_tok_ads_brand_identity_request)
Set TikTok brand identity

Set or update the Brand Identity (display name + avatar) for a `tiktokads` SocialAccount.  TikTok requires every ad to carry an `identity_id + identity_type` pair. The Brand Identity is the CUSTOMIZED_USER alternative to attributing ads to a real @username (TT_USER).  ### What this route does  1. Uploads the supplied image to TikTok. 2. Creates the identity via `/v2/identity/create/`. 3. Caches the resulting `identity_id` on the account, so subsequent `POST /v1/ads/create` calls can opt into it via `identityType: 'CUSTOMIZED_USER'`.  ### Linked accounts  Configurable on every `tiktokads` account, including linked-mode ones (those with a posting account on the same profile).  Configuration is idempotent and harmless when posting is also connected. The default ad-create path still prefers TT_USER, and CUSTOMIZED_USER is only used per-ad when the caller explicitly opts in.  ### Updating an identity  TikTok identities are immutable post-creation. Re-saving creates a new identity on TikTok and swaps the cached id. The old identity stays orphaned on TikTok's side (harmless, no billing impact).  Alternative: pass `brandIdentity` directly on `POST /v1/ads/create` to configure on first ad creation in a single round-trip. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**configure_tik_tok_ads_brand_identity_request** | [**ConfigureTikTokAdsBrandIdentityRequest**](ConfigureTikTokAdsBrandIdentityRequest.md) |  | [required] |

### Return type

[**models::ConfigureTikTokAdsBrandIdentity200Response**](configureTikTokAdsBrandIdentity_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_ad_roll_ads_credentials

> models::ConnectAdRollAdsCredentials200Response connect_ad_roll_ads_credentials(connect_ad_roll_ads_credentials_request)
Connect AdRoll conversions

Connect an AdRoll advertisable with its Advertisable EID, its Pixel EID and the Server Access Token for the AdRoll Conversions and Events API. The token is stored encrypted.  - Your AdRoll account manager (or AdRoll Customer Support) issues the Server Access Token on request. It is not self-serve, and it is not a Personal Access Token. - Both EIDs are in your AdRoll Pixel code (Analytics, Insights, Website, View Pixel), as `adroll_adv_id` and `adroll_pix_id`. - AdRoll cannot check a token without an event, so it is not checked here. A token AdRoll refuses makes the connection ask to be reconnected.  The account then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules).  - Each event needs the AdRoll click id (`clickIds.adct`) or first-party cookie (`clickIds.adroll_fpc`), `ipAddress` and `sourceUrl`. - `PageView`, `Search`, `AddToCart` and `Purchase` map to AdRoll's events; AdRoll's own event names pass through. - AdRoll has no dedup: send each event once, from the server or the AdRoll Pixel.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_ad_roll_ads_credentials_request** | [**ConnectAdRollAdsCredentialsRequest**](ConnectAdRollAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectAdRollAdsCredentials200Response**](connectAdRollAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_ads

> models::ConnectAds200Response connect_ads(platform, profile_id, identity_provider, login_mode, permission_level, scopes, page_id, account_id, redirect_url, headless, force, rebind, ad_account_id, ad_account_ids, welcome, brand_name, logo_url, primary_color, welcome_theme)
Connect ads for a platform

Starts connecting a platform's ads account, giving you a dedicated ads connection to manage campaigns without touching posting accounts. It creates a dedicated ads SocialAccount for the specified platform.  Ads accounts appear as regular SocialAccount documents with ads platform values (e.g., metaads, tiktokads) in GET /v1/accounts.  ### Meta business login (opt-in)  Set `loginMode=business` for `facebook` or `instagram` to use Facebook Login for Business and a Business Integration System User token. No posting account is created or required.  This mode always returns an authUrl. It returns 503 when the server has no META_ADS_CONFIG_ID. Complete the dialog in a browser.  The callback creates or reconnects only the metaads account, preserving its ID and history. Non-empty successful subscription results replace subscribedAdAccountIds to remove stale grants; an empty result leaves routing unchanged.  #### Reconnecting  A reconnect is accepted when the new grant shares at least one ad account with the existing connection, so re-running the dialog can add, drop or swap ad accounts.  The existing connection's ad accounts are its scopedAdAccountIds plus the previous grant, or the ad accounts its old token can read when neither is stored.  - A grant with zero overlap is refused before changing the account and redirects with `error=invalid_field_value` and `error_reason=reconnect_mismatch` (disconnect and connect again to switch). - When the previous ad accounts cannot be read at all, it redirects with `error=reconnect_required`.  On an accepted reconnect the scope is rebuilt from the new grant:  - `adAccountIds` passed on the re-auth become the scope. - Otherwise a stored scope keeps its ad accounts that are still granted, plus any granted for the first time. - An unscoped connection follows the new grant.  #### Page selection  Pass `pageId` to select a granted Page for creatives and lead forms. Without it, API integrations reuse the previous Page on a reconnect, or bind the first granted Page on a new connection, even when several Pages were granted.  Every granted Page is listed in metadata.availablePages; change the bound Page with PUT /v1/accounts/{accountId}/facebook-page.  Only a Page outside the grant fails (a pageId you passed, or the previous Page on a reconnect without pageId), with `error_reason=page_not_granted` and the granted Page IDs in `error_message`.  Dashboard session logins use the sole current grant automatically, or open the existing Facebook Page picker for several grants, including reconnects. Selection completes the Meta Ads connection.  Meta requires a business portfolio for business login. A grant with no ad accounts (or without the requested ones) fails with `ad_accounts_not_granted`; create a portfolio (https://www.facebook.com/business/help/1710077379203657) and connect again.  Do not send `force` with loginMode=business: it is ignored, since every business login runs the reconnect checks.  #### Result redirects  Success redirects with connected=metaads, profileId and accountId.  Every failure after Meta's dialog redirects to redirect_url (or the dashboard) with `error`, `platform=metaads`, `error_message`, `request_id` and `stage`, plus `is_user_fixable` and `error_reason` when known. `error` is the API error code:  - `invalid_field_value`, with `error_reason`:   - `no_pages_granted`: no Page ticked   - `page_not_granted`: pageId not in the grant   - `ad_accounts_not_granted`: no ad account granted, or not the requested ones (often no business portfolio)   - `reconnect_mismatch`: the grant shares no ad account with the existing connection - `reconnect_account_mismatch`: a `rebind=true` login does not reach the connection's ad account, business or (when it stores neither) Page - `reconnect_required`, `ads_addon_required`, `payment_required` and the profile gates of GET /v1/connect/{platform} - `invalid_state` with `error_reason=state_expired`: after the 30-minute window - `connection_failed`: Meta refuses the code (e.g. a replayed callback) - `meta_ads_authorization_denied`: a denial in the dialog, with the `platform_error*` params  Only a state that cannot be decrypted at all still answers 400 JSON, since it names no redirect_url.  #### Tokens  Business login reports metadata.tokenType=system-user in GET /v1/accounts. Meta sends no expiry, so tokenExpiresAt is absent, and the token is never refreshed. Meta can still revoke it (code 190, subcode 460, 464 or 465, rarely): listen for account.disconnected.  Subsequent classic requests can change the ad-account scope using the business token. force=true (or disconnecting the business connection first) switches the profile to the standard Facebook login; the ads account is then held by the user token.  When the profile's accounts are already one per ad account of a single business login, `adAccountIds` adds an account per new entry. Existing accounts are never de-scoped: disconnect an account to remove its ad account.  With several of those accounts, disconnect each of them instead of passing force=true to switch to the standard Facebook login.  ### Same-token platforms (facebook, instagram, linkedin, pinterest)  The ads SocialAccount (metaads, linkedinads, pinterestads) reuses the OAuth token of the parent posting account, but only when:  - an active parent exists, and - its login asked for the ads permissions: ads_management and ads_read for facebook and instagram, r_ads and rw_ads for linkedin, ads:read and ads:write for pinterest. A read-only ads connection needs only the read one.  In that case no extra OAuth happens and the response is alreadyConnected: true.  When no such parent exists, or the scopes are missing, the endpoint returns an authUrl and a full OAuth round trip is required.  The exception is a linkedin or pinterest ads account that already works: it keeps its own login and answers alreadyConnected, unless accountId names another posting account or scopes asks for more access than it has.  Errors:  - 400 RECONNECT_REQUIRED: a parent exists but carries no token usable for ad accounts - 403 ADS_ADDON_REQUIRED: no ads access (independently of the branch) - 402 PAYMENT_REQUIRED: the billing gate is closed (independently of the branch)  #### Meta Ads needs a Facebook Page  Connecting Meta Ads (via facebook or instagram) requires a Facebook Page. Not because the ad account is read through a Page, but because both parent posting accounts are:  - the facebook flow only offers Pages you manage - the instagram flow with loginMethod=facebook_login only offers Instagram accounts linked to one of those Pages  Without a Page there is no parent account to inherit a token from. A user who manages no Facebook Page cannot complete this connection, and the facebook flow ends with error=no_facebook_pages.  ### Separate-token platforms (tiktok, twitter)  Starts the platform-specific marketing API OAuth flow and creates an ads SocialAccount (tiktokads, xads) with its own token. If the ads account already exists, returns alreadyConnected: true.  - twitter (X Ads): accountId is REQUIRED. There's no ads-only mode, because tweets need to be authored by a real X user. - tiktok: accountId is OPTIONAL.  #### TikTok with or without accountId  - With accountId, the new tiktokads account links to that posting account (parentAccountId set), so Spark Ads + standalone ads using the posting TT_USER identity become available. - Without accountId, ads-only mode kicks in: the new tiktokads account has parentAccountId=null and standalone ads use a synthetic CUSTOMIZED_USER (\"Brand Identity\"). Spark Ads are unavailable because TikTok requires a posting account for them.  The Brand Identity is configured separately via PATCH /v1/connect/tiktok-ads (or inline on POST /v1/ads/create via the brandIdentity field).  ### Standalone platforms (googleads)  Starts the Google Ads OAuth flow and creates a standalone ads SocialAccount (googleads) with no parent.  - If the account already exists and has at least one discovered Google Ads customer account, returns alreadyConnected: true. - When the profile's accounts are already one per ad account of a single Google login, it also returns alreadyConnected: true and adds an account per new `adAccountIds` entry. Existing accounts are never de-scoped, and `accountId` is a reused account. - Accounts of several Google logins return an authUrl to sign in again. - When the existing connection has zero customer accounts (metadata.googleAdsCustomerIds is empty) or is flagged needsReconnection, it returns an authUrl instead. Completing it reconnects the same account (same accountId) and re-runs ad account discovery.  Discovery includes the client accounts under every manager (MCC) the Google user can reach. It also includes Google Ads test accounts, which Google always reports with status CLOSED.  When discovery finds no usable customer account, the callback saves nothing and redirects with `error=google_ads_no_ad_accounts`, `platform=googleads` and an `error_message`.  The message names each customer the Google user can reach and why it was left out (for example CUSTOMER_NOT_ENABLED). Sign in with a Google user that has access to the ad account or to its manager account.  When the user unticks the Google Ads permission on Google's consent screen, the callback saves nothing and redirects with `error=missing_google_permissions`, `platform=googleads`, `is_user_fixable=true` and `missing_scopes`.  An existing connection whose token lacks that permission is flagged needsReconnection, and the health endpoints report \"Google Ads permission not granted\". This endpoint then returns an authUrl for it.  ### Standalone platforms (redditads)  Starts the Reddit Ads OAuth flow (Reddit permissions `adsread`, `adsedit` and `adsconversions`) and creates a standalone ads SocialAccount (redditads) with no parent, separate from any organic `reddit` posting account. It is reached only as `redditads` in the path.  If an active Reddit Ads connection already exists on the profile, is not flagged needsReconnection and holds every one of those permissions, returns alreadyConnected: true. Otherwise it returns an authUrl; completing it reconnects the same account (same accountId).  A connection authorized without `adsconversions` keeps managing ads, but:  - the health endpoints list an issue asking to reconnect Reddit Ads and allow every permission - the Conversions API answers 403 `reconnect_required` - this endpoint returns an authUrl for it  Discovery lists every Reddit ad account the Reddit user can reach. The callback redirects with `platform=redditads` and:  - `error=reddit_ads_scope_not_granted`: the user unticks `adsread` or `adsedit` on Reddit's consent screen (nothing is saved) - `error=reddit_ads_no_ad_accounts`: the user reaches no Reddit ad account  Without `redirect_url` the browser lands on the Zernio dashboard's ad account picker for the new connection.  ### Standalone platforms (microsoftads)  Starts the Microsoft Advertising OAuth flow and creates a standalone ads SocialAccount (microsoftads) with no parent. It is reached only as `microsoftads` in the path.  Microsoft Advertising users sign in with a Microsoft account by default. A user who signs in to ads.microsoft.com with Google passes `identityProvider=google`, and the flow runs on Google's consent screen instead.  If an active Microsoft Ads connection already exists on the profile, is not flagged needsReconnection and was signed in with the same identity provider, returns alreadyConnected: true. Otherwise it returns an authUrl; completing it reconnects the same account (same accountId).  Discovery lists every Microsoft Advertising ad account the user can reach. The callback redirects with `platform=microsoftads` and:  - `error=microsoft_ads_scope_not_granted`: the user declines the Microsoft Advertising permission (nothing is saved) - `error=microsoft_ads_unknown_user`: the account that signed in is not a Microsoft Advertising user, for example a Google user connecting without `identityProvider=google` (nothing is saved) - `error=microsoft_ads_no_ad_accounts`: the user reaches no Microsoft Advertising ad account  Without `redirect_url` the browser lands on the Zernio dashboard's ad account picker for the new connection.  ### Standalone platforms (snapchatads)  Starts the Snap Marketing API OAuth flow and creates a standalone ads SocialAccount (snapchatads) with no parent. It is reached only as `snapchatads` in the path.  A profile that already sends conversions through a pasted Snap Pixel token (POST /v1/connect/snapchat-ads/credentials) keeps that connection: the OAuth upgrades it in place (same accountId) and conversions keep flowing to the same pixel.  Discovery lists every ad account of every Snapchat organization the user belongs to. The callback redirects with `platform=snapchatads` and:  - `error=snapchat_ads_auth_failed`: the user declines on Snapchat's consent screen, or Snapchat refuses the sign-in (nothing is saved) - `error=snapchat_ads_access_denied`: the signed-in Zernio user cannot reach the profile the connect was started for - `error=snapchat_ads_no_ad_accounts`: the user reaches no Snapchat ad account  Without `redirect_url` the browser lands on the Zernio dashboard's ad account picker for the new connection. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** | Platform to connect ads for. Only platforms with ads support are accepted.  In classic mode, `instagram` requires an Instagram account connected with loginMethod=facebook_login whose token carries ads_management and ads_read. With an account connected through the default instagram_login flow no ads account can be created; do not use this value for those accounts.  | [required] |
**profile_id** | **String** | Your Zernio profile ID | [required] |
**identity_provider** | Option<**String**> | Microsoft Ads only. How the user signs in to Microsoft Advertising: `google` for a Microsoft Advertising login that is a Google account. `google` on any other platform returns 400 `invalid_field_value`. |  |[default to microsoft]
**login_mode** | Option<**String**> | Meta ads authorization mode. Business login is opt-in for Facebook and Instagram; classic preserves the posting-account flow. |  |[default to classic]
**permission_level** | Option<**String**> | Business login only. Ad-account permission the connection's system user will hold.  - `full`: asks the owner for Full control (MANAGE). Required to create pixels and other account-level assets through Zernio. - `advertise`: asks for Manage campaigns (ADVERTISE), enough for campaigns, ad sets, creatives, ads, media and reporting. For owners who will not grant billing-level control to an integration.  Either way, Meta only lets a business admin complete the grant. 503 if the advertise configuration is not set up.  |  |[default to full]
**scopes** | Option<**String**> | `ads_only` (facebook only) connects full ads access with a consent screen that asks only for the ads permissions. Leaving `scopes` out or passing `ads` keeps the full consent.  - Asked: `pages_show_list` and `pages_read_engagement` (the Page picker), `business_management`, `pages_manage_metadata` (Lead Ads webhooks), `ads_management`, `ads_read`, `leads_retrieval`, `pages_manage_ads` and `instagram_basic`. - Left out: Page posting, comments, messaging and Page insights (`pages_manage_posts`, `pages_manage_engagement`, `pages_read_user_content`, `pages_messaging`, `page_events`, `read_insights`). Ad accounts, campaigns, audiences, lead forms and Instagram placements work as with `ads`. - 400 `INVALID_FIELD_VALUE` (`param: scopes`) on other platforms and with `loginMode=business`. For Instagram ads use `facebook`: both land on the same Meta ads connection. - 409 `INVALID_RESOURCE_STATE` (`param: scopes`) when the profile's Facebook account posts or holds more than ads and must sign in again (`force=true`, or a token that needs a reconnect). Connect with `scopes=ads` instead: without `force`, it reuses that account's token when the token already holds the ads permissions. - A headless connect passes `scopes` from its `select_page` redirect on to `POST /v1/connect/facebook/select-page`.  `ads_read` connects read-only: every ad write through the connection answers 403 `ads_connection_read_only`, and reads and insights work as usual.  - facebook, linkedin and pinterest: the platform is asked only for its ads read scopes (Meta `ads_read`, LinkedIn `r_ads` and `r_ads_reporting`, Pinterest `ads:read` and `pins:read`) and the scopes every connect on it asks for (Meta `pages_show_list` and `pages_read_engagement`). - googleads, microsoftads, snapchatads, tiktok and twitter have no read-only OAuth scope: the consent screen is the same as for `ads`, and only Zernio enforces read-only. For Amazon Ads pass `scopes=ads_read` on `GET /v1/connect/amazonads`. - 400 `INVALID_FIELD_VALUE` (`param: scopes`) on other platforms and with `loginMode=business`. For Meta use `facebook`: the Instagram variant of the login always asks for Page permissions, and both land on the same Meta ads connection.  A reconnect never narrows: `ads_read` on a full connection keeps it full, and an explicit `ads` gives a read-only one write access. Leaving `scopes` out connects with full access the first time and keeps the connection's access on a reconnect.  When the profile's posting account holds more than `ads_read` and must sign in again, the request answers 409 `INVALID_RESOURCE_STATE` (`param: scopes`). Add `ads_read` to that account first with `GET /v1/connect/{platform}?scopes=<its areas>,ads_read`.  |  |
**page_id** | Option<**String**> | Business login only. Facebook Page ID to select from the token grants for ad creatives and lead forms. A business login must grant at least one Page: a grant without one redirects with error=invalid_field_value and error_reason=no_pages_granted. |  |
**account_id** | Option<**String**> | Existing SocialAccount ID.  - `twitter` (X Ads): required. - `tiktok`: optional. Omit it for ads-only mode (no TikTok posting account linked; ad creation uses a Brand Identity instead of a TT_USER). - Same-token platforms (`facebook`, `instagram`, `linkedin`, `pinterest`): picks which posting account the ads connection uses when the profile holds several of that platform. With one, it can be omitted. - Standalone platforms (`googleads`, `redditads`, `microsoftads`, `snapchatads`): ignored.  On same-token platforms, an id that names no active account of the platform on the profile is ignored. Exception: with `force=true`, when it names the posting account the profile's ads connection hangs off, that account is no longer connected.  In that case the call returns 409 `reconnect_required` instead of reconnecting another account. Reconnect it via GET /v1/connect/{platform} first.  |  |
**redirect_url** | Option<**String**> | Custom URL the browser is sent to once the OAuth flow finishes. When omitted, the browser lands on the Zernio dashboard. Honored on every ads platform, including the separate-token (`tiktok`, `twitter`) and standalone (`googleads`, `redditads`, `microsoftads`) flows.  MUST be an absolute http(s) URL or a custom app scheme for mobile deeplinks (e.g. myapp://callback). A relative path is rejected with 400 INVALID_REDIRECT_URL.  On success:  - `tiktok`: lands on the URL unchanged. - `twitter`, `googleads`, `redditads`, `microsoftads` and `snapchatads`: append `connected` (the ads platform id: `xads`, `googleads`, `redditads`, `microsoftads` or `snapchatads`), `profileId`, `accountId` (the ads connection) and `username`. - Same-token platforms (`facebook`, `instagram`, `linkedin`, `pinterest`): append `connected`, `profileId`, `accountId`, `username` and, on API-key calls, `connect_token`.  On failure the same error contract applies as on GET /v1/connect/{platform}: `error` and `platform` are always appended, other params are optional, and the value list there is not exhaustive.  On the tiktok, twitter, googleads, redditads, microsoftads and snapchatads flows, `platform` carries the ads platform id (`tiktokads`, `xads`, `googleads`, `redditads`, `microsoftads`, `snapchatads`), not the value used in the request path.  |  |
**headless** | Option<**bool**> | Enable headless mode (same-token platforms only) |  |[default to false]
**force** | Option<**bool**> | Force a fresh OAuth even when an account already exists.  Normally the endpoint returns `alreadyConnected: true` whenever a connected account is found, keyed off its active state rather than token liveness. On linkedin, a login without the ads permissions gets an `authUrl` instead.  Set `force=true` to skip that check and always receive an `authUrl`. Completing the returned OAuth refreshes the stored token on the existing posting and ads accounts in place.  An `alreadyConnected` response re-runs ad discovery and webhook subscriptions in the background at most once every 15 minutes per ads account (always when the call changes the ad-account scope), so it is not a sync trigger.  To check the connection's health, read GET /v1/ads/accounts?accountId=<ads account ID>.  |  |[default to false]
**rebind** | Option<**bool**> | Moves an existing Meta connection to the Facebook user who completes this login, keeping its accountId and history. Only the workspace owner or an admin with access to every profile can rebind, through a dashboard session or a full-scope API key with write access; any other caller gets 403 `insufficient_permissions`.  `accountId` is required (400 `missing_required_field`), and other platforms answer 400 `invalid_field_value`.  With `loginMode=business` (facebook or instagram), `accountId` is the Meta Ads connection to move (404 `account_not_found` when it is not one on this profile). On the classic login (facebook only), it is the profile's Facebook account to move (400 `invalid_field_value` otherwise).  Nothing changes unless the new login reaches what the connection stores. With business login, that is the connection's own ad account on a connection per ad account, else its business or one of its known ad accounts, and its Page only when it stores none of those.  Otherwise business login redirects with `error=reconnect_account_mismatch`. On the classic login the same Page must be picked, else POST /v1/connect/facebook/select-page answers 409 `reconnect_account_mismatch`.  |  |[default to false]
**ad_account_id** | Option<**String**> | Scopes ad sync to a single platform ad account. Without it, sync covers every ad account the connected token can see. For multiple accounts use `adAccountIds` instead.  Supported on:  - `facebook`/`instagram` (Meta): `act_<digits>`. - `linkedin`: bare numeric sponsored-account id. - `googleads`: bare customer id digits. - `redditads`: Reddit ad account id, `a2_<id>` or `t2_<id>`. - `microsoftads`: bare numeric account id (the Id, not the account number). - `snapchatads`: Snapchat ad account UUID. - `twitter` (X Ads): base36 account id. - `tiktok` (TikTok Ads): numeric advertiser id.  `pinterest` has no ads discovery, so it ignores it.  **Meta validation** against the connected token:  - An id the token cannot see returns 400 `invalid_field_value`. - An id it can see but that Meta marks unusable for ads (disabled, closed, under risk review, settlement pending) returns 400 `ad_account_unusable` with `details.accountStatus` (Meta's `account_status`) and, when Meta gives one, `details.disableReason`. - Unsettled and in-grace accounts are accepted, matching the `selectable` flag of `GET /v1/ads/accounts`.  **Effects**: setting a scope removes already synced ads, campaigns, ad sets and keywords from de-scoped ad accounts. On Meta it also decides which ad accounts Zernio subscribes to ad-account webhooks: only the scoped ones, instead of every ad account the login can reach.  **Through OAuth**: on Meta the scope is kept when this call returns an `authUrl`, so the Meta Ads account created after OAuth is scoped (only its scoped ad accounts synced and subscribed) from the start.  On `googleads`, `redditads`, `microsoftads` and `snapchatads` it is kept through OAuth when `redirect_url` is set, so the new connection syncs only scoped ad accounts from the first sync.  On `tiktok` it is kept through OAuth with or without `redirect_url`. The TikTok Ads connection holds only the scoped advertisers from the first sync, and is named after the first of them. Its `platformUserId` and cached Brand Identity follow that advertiser too.  A TikTok login otherwise reaches every advertiser of every Business Center it belongs to. Advertisers the login does not reach are ignored; when it reaches none of them, the connection keeps every advertiser.  On an existing TikTok Ads connection, ids it does not reach are ignored, and a list it reaches none of returns 400 `invalid_field_value`. A reconnect keeps the stored scope, minus advertisers the new login no longer reaches.  **Reconnects**: business-login reconnects preserve the existing scope; supplied IDs are checked against the new grant. To change the scope after migration, call this endpoint with the IDs and omit loginMode.  |  |
**ad_account_ids** | Option<[**Vec<String>**](String.md)> | Scope ad sync to multiple platform ad accounts (same platform support and id shapes as `adAccountId`). Repeat the param (`?adAccountIds=act_1&adAccountIds=act_2`) or comma-separate (`?adAccountIds=act_1,act_2`).  - Persisted server-side. On a connection not split into one account per ad account, the latest call wins, and de-scoped ad accounts have their synced ads, campaigns, ad sets and keywords removed. - Where ad accounts are already split into one account each, the call only adds accounts for new ids and never removes one (disconnect that account instead). - At most 25 ids per call; more returns 400 `invalid_field_value` (`param: adAccountIds`). - Meta, Google, LinkedIn, X, Reddit, Microsoft, TikTok and Snapchat: the first call with `adAccountIds` (or `adAccountId`) on a connection not split yet turns it into one account per ad account. - The connection keeps its `accountId` for the first id. Each other id gets its own account with the same token, listed in GET /v1/accounts. - If the profile already holds an account for that first ad account (an earlier connect), that account is deleted and replaced by the connection: its posts move to the connection and its old `accountId` returns 404. - On Meta only the scoped ad accounts get webhook subscriptions, including when the call starts a fresh OAuth. - On Meta, ad accounts left out of the scope are unsubscribed from Zernio's ad-account webhooks (unless another connection still holds them) and are no longer stored, so syncs do not add them back. `GET /v1/ads/accounts` lists them (`selected: false`) only with `live=true`; passing them again reselects them. - On TikTok, advertisers left out of the scope are no longer synced or stored either, and are listed (`selected: false`) only with `live=true`. - On TikTok, pixels, tracking tags, offline events, targeting search and Brand Identity default to the first selected advertiser. A TikTok Ads connection with no scope keeps every advertiser the login reaches, as before. - Omitting both `adAccountId` and `adAccountIds` keeps any previously persisted scope unchanged (no scope means every reachable ad account).  |  |
**welcome** | Option<**bool**> | When `true`, `authUrl` opens on the Zernio-hosted welcome screen with your brand, as on GET /v1/connect/{platform}, naming the ads platform (\"<brandName> wants to connect to your Meta Ads\").  - With no `redirect_url`, the flow ends on the branded result page instead of the Zernio dashboard. - Shown only with `welcome=true`: the workspace's saved \"on by default\" (`PUT /v1/connect/welcome-screen`) applies to GET /v1/connect/{platform} only, so ads links behave as before unless you opt in. The saved brand still fills in what the call leaves out. - Without `adAccountId` or `adAccountIds`, on Meta, Google, LinkedIn, X, Reddit, Microsoft and TikTok, the user then picks the ad accounts to connect on a branded Zernio-hosted page (skipped when the login reaches only one). On Meta and TikTok that page starts with no ad account selected and offers Select all. - After that page the flow ends on your `redirect_url` with `connected` set to the ads platform and `accountId` to the ads connection. - Cannot be combined with `headless=true` (400 `INVALID_FIELD_VALUE`). - Responses with `alreadyConnected: true` carry no `authUrl`, so they show no screen.  |  |
**brand_name** | Option<**String**> | Welcome screen only: your product name in its heading. Same rules as on GET /v1/connect/{platform}. |  |
**logo_url** | Option<**String**> | Welcome screen only: https URL of your square logo. Rejected with 400 `INVALID_FIELD_VALUE` when the welcome screen is not shown. |  |
**primary_color** | Option<**String**> | Welcome screen only: hex colour (`#RRGGBB`) of its button. |  |
**welcome_theme** | Option<**String**> | Welcome screen only: a URL-encoded JSON object restyling and rewording the welcome screen and the result page, with the keys documented on GET /v1/connect/{platform}. Rejected when the welcome screen is not shown. |  |

### Return type

[**models::ConnectAds200Response**](connectAds_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_app_lovin_ads_credentials

> models::ConnectAppLovinAdsCredentials200Response connect_app_lovin_ads_credentials(connect_app_lovin_ads_credentials_request)
Connect an AppLovin account (not available yet)

**Not available yet.** AppLovin has not given Zernio access to its Campaign Management API, so this call answers 403 `platform_not_available_yet` and saves nothing. The rest of this description is how it will work once AppLovin opens.  Connect an AppLovin account (Axon ads) with the Conversion API key and Event Key from the Keys page of AppLovin Axon Ads Manager, the Campaign Management API key with its account id, or all of them.  Zernio checks each key set with AppLovin before saving it.  - With the conversion keys, the account receives the conversion events you forward to it (`POST /v1/events`, forwarding rules), and its Event Key works as a site tag on tracking sites. - With the Campaign Management keys, Zernio reads, creates and manages the account's campaigns and creative sets (`/v1/ads`). - Connecting the Campaign Management keys to a profile that already has the conversion keys adds them to the same connection. A connection made with the Campaign Management keys only cannot take the conversion keys later: connect all keys together instead.  Add the optional Report Key to sync AppLovin spend. Every few hours Zernio reads spend, impressions and clicks per campaign and creative set for the last 7 days, so AppLovin campaigns show in the ads campaign listings and in campaign results.  Connecting again without a key keeps the one already saved.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_app_lovin_ads_credentials_request** | [**ConnectAppLovinAdsCredentialsRequest**](ConnectAppLovinAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectAppLovinAdsCredentials200Response**](connectAppLovinAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_attentive_credentials

> models::ConnectAttentiveCredentials200Response connect_attentive_credentials(connect_attentive_credentials_request)
Connect an Attentive company

Connect Attentive with the API key of a custom app (Integrations, Custom apps) that can write Custom Events and eCommerce events.  Zernio reads the key's company from Attentive once to check it, then sends the events you forward to it to Attentive. Connecting the same company again replaces its key.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_attentive_credentials_request** | [**ConnectAttentiveCredentialsRequest**](ConnectAttentiveCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectAttentiveCredentials200Response**](connectAttentiveCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_awin_credentials

> models::ConnectAwinCredentials200Response connect_awin_credentials(connect_awin_credentials_request)
Connect an Awin advertiser

Connect Awin with your advertiser id and an API key (Settings, User settings, API credentials).  Zernio checks the key with one test order (`isTest`, not tracked by Awin) before saving it. Events sent with `testCode` reach Awin the same way.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_awin_credentials_request** | [**ConnectAwinCredentialsRequest**](ConnectAwinCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectAwinCredentials200Response**](connectAwinCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_bluesky_credentials

> models::ConnectBlueskyCredentials200Response connect_bluesky_credentials(connect_bluesky_credentials_request)
Connect Bluesky account

Connect a Bluesky account using identifier (handle or email) and an app password. To get your userId for the state parameter, call GET /v1/users which includes a currentUserId field. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_bluesky_credentials_request** | [**ConnectBlueskyCredentialsRequest**](ConnectBlueskyCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectBlueskyCredentials200Response**](connectBlueskyCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_chargebee_credentials

> models::ConnectChargebeeCredentials200Response connect_chargebee_credentials(connect_chargebee_credentials_request)
Connect a Chargebee site

Connect a Chargebee site with its name (the part of its URL before `.chargebee.com`) and a Full-Access API key (Settings, Configure Chargebee, API Keys). A test site (`<name>-test`) connects the same way.  Zernio checks the key, then registers its own webhook endpoint on the site (`payment_succeeded`, `payment_refunded`, `credit_note_created`). A site holds at most five webhook endpoints.  Chargebee signs no webhook, so the endpoint is protected with basic auth: Zernio generates the password and keeps it and the key encrypted. Disconnecting removes the endpoint; connecting the same profile again replaces both.  Paid invoices and refunds are stored as `Purchase` events (source `chargebee`) and counted in campaign results. They go to the ad platforms only once forwarding is turned on (`PATCH /v1/accounts/{accountId}/chargebee-settings`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_chargebee_credentials_request** | [**ConnectChargebeeCredentialsRequest**](ConnectChargebeeCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectChargebeeCredentials200Response**](connectChargebeeCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_criteo_ads_credentials

> models::ConnectCriteoAdsCredentials200Response connect_criteo_ads_credentials(connect_criteo_ads_credentials_request)
Connect a Criteo partner

Connect a Criteo partner by its partner ID, the account your Criteo OneTag sets. Criteo's server-to-server website events endpoint takes no credential, so nothing secret is stored and nothing is checked with Criteo.  The account then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules). Each event needs the person's `email` (sent SHA-256 hashed), `ipAddress` and `sourceUrl`. `Purchase`, `AddToCart`, `InitiateCheckout`, `AddPaymentInfo`, `ViewContent` and `PageView` are sent as Criteo's events; any other name is refused.  Criteo does not dedupe a server event against the same event from the browser OneTag, so send each event one way only. Your Criteo representative may need to turn on server-to-server events for the partner.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_criteo_ads_credentials_request** | [**ConnectCriteoAdsCredentialsRequest**](ConnectCriteoAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectCriteoAdsCredentials200Response**](connectCriteoAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_custom_endpoint_credentials

> models::ConnectCustomEndpointCredentials200Response connect_custom_endpoint_credentials(connect_custom_endpoint_credentials_request)
Connect a custom endpoint

Connect your own HTTP endpoint as a conversions destination. It then works like any other destination: `GET /v1/ads/conversions/destinations` lists it, forwarding rules send to it with their filters, value rules, dedup and consent, and every send shows in the delivery log.  The `url` must use https, resolve to a public address (private, loopback, link-local and cloud metadata addresses are refused, on every request) and answer without redirecting: redirects are never followed.  Before saving, Zernio posts a test event (`test: true`) to the URL. Nothing is saved unless the endpoint answers it with a 2xx.  Every request is a JSON batch of up to 100 events:  - Signed the Standard Webhooks way: `webhook-id`, `webhook-timestamp` and `webhook-signature` (`v1,` and the base64 HMAC-SHA256 of `{webhook-id}.{webhook-timestamp}.{body}`, keyed with the signing secret). - Emails, phone numbers, external ids, names and addresses arrive SHA-256 hashed after Meta's and Google's normalization. - A 429, a 5xx or no answer is retried. A 2xx body `{\"rejected\":[{\"eventId\":\"...\",\"message\":\"...\"}]}` fails just those events.  One connection per URL in a profile: connecting the same URL again replaces its headers and keeps its signing secret, which the response returns again.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_custom_endpoint_credentials_request** | [**ConnectCustomEndpointCredentialsRequest**](ConnectCustomEndpointCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectCustomEndpointCredentials200Response**](connectCustomEndpointCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_discord_channel

> connect_discord_channel(connect_discord_channel_request)
Connect a Discord channel

Finalize a Discord connect by binding channels to a profile. Served by a dedicated route, so it is not reachable through POST /v1/connect/{platform}. One connected account per channel: send channelIds to connect several channels of the server at once, or repeat the call with a different channelId.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_discord_channel_request** | [**ConnectDiscordChannelRequest**](ConnectDiscordChannelRequest.md) |  | [required] |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_impact_credentials

> models::ConnectImpactCredentials200Response connect_impact_credentials(connect_impact_credentials_request)
Connect an Impact program

Connect impact.com with an access token (Settings, API) that can read Campaigns and write Conversions, the program the conversions count in and the event type they count as.  Zernio lists the account's programs once to check the token, then sends the conversions you forward to it to `<programId>:<eventTypeId>`. Another event type of the same account is another forwarding rule with that `destinationId`.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_impact_credentials_request** | [**ConnectImpactCredentialsRequest**](ConnectImpactCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectImpactCredentials200Response**](connectImpactCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_klaviyo_credentials

> models::ConnectKlaviyoCredentials200Response connect_klaviyo_credentials(connect_klaviyo_credentials_request)
Connect a Klaviyo account

Connect Klaviyo with a private API key (Settings, API keys) that has the Events (write) and Accounts (read) scopes.  Zernio reads the key's account once to check it, then sends the events you forward to it (`POST /v1/events`, forwarding rules) to Klaviyo's Events API. Connecting the same account again replaces its key.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_klaviyo_credentials_request** | [**ConnectKlaviyoCredentialsRequest**](ConnectKlaviyoCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectKlaviyoCredentials200Response**](connectKlaviyoCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_line_credentials

> models::ConnectLineCredentials200Response connect_line_credentials(connect_line_credentials_request)
Connect LINE Official Account

Connect a LINE Official Account with the Channel ID and Channel secret of its Messaging API channel (LINE Official Account Manager > Settings > Messaging API, also shown in the LINE Developers Console under the channel's Basic settings).  Zernio issues a channel access token, reads the bot's profile and sets the channel's webhook URL for you. A channel has one webhook URL, so if it already pointed somewhere else, that integration stops receiving events; the response names it in `webhook.previousUrl`.  Two settings stay on the customer's side, in LINE Official Account Manager > Settings > Response settings. `nextSteps` in the response lists them:  - Turn on Webhooks. Until it is on, LINE delivers nothing to Zernio. LINE's API cannot turn it on, so Zernio reads it back as `webhook.active`.   When it is `false`, `message` and the first entry of `nextSteps` say to turn it on. `GET /v1/accounts/{accountId}/health` keeps reporting it after connect. - Turn off auto-response and greeting messages.  Reconnecting the same channel on the same profile updates the existing account. To get your userId for the state parameter, call GET /v1/users which includes a currentUserId field. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_line_credentials_request** | [**ConnectLineCredentialsRequest**](ConnectLineCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectLineCredentials200Response**](connectLineCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_mailchimp_credentials

> models::ConnectMailchimpCredentials200Response connect_mailchimp_credentials(connect_mailchimp_credentials_request)
Connect a Mailchimp account

Connect Mailchimp with an API key (Profile, Extras, API keys). The key ends with its data center, such as `-us6`.  Zernio reads the key's account once to check it. Connecting the same account again replaces its key.  Each event you forward to one of its audiences (`POST /v1/events`, forwarding rules) adds the email as a transactional contact when it is new (an existing member keeps its status), tags it with the event name and records the event on it.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_mailchimp_credentials_request** | [**ConnectMailchimpCredentialsRequest**](ConnectMailchimpCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectMailchimpCredentials200Response**](connectMailchimpCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_nextdoor_ads_credentials

> models::ConnectNextdoorAdsCredentials200Response connect_nextdoor_ads_credentials(connect_nextdoor_ads_credentials_request)
Connect Nextdoor Ads conversions

Connect a Nextdoor pixel with its pixel ID and a Conversions API access token. The token is stored encrypted.  - Nextdoor must first approve Conversions API access for the advertiser: request it with the Ads and Conversion API Request Form (developer.nextdoor.com/reference/applying-for-access); Nextdoor signs a Conversions API agreement per advertiser. - Once approved, generate the token in Nextdoor Ads Manager under Business Settings, Ads API, Generate token. The pixel ID is under Assets, Pixels. - Nextdoor cannot check a token without an event, so it is not checked here. A token Nextdoor refuses later makes the connection ask to be reconnected.  The pixel then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules).  - Each event needs `clickIds.ndclid` (the Nextdoor click id on the landing URL), an `email` or a US `phone`. Personal details are sent SHA-256 hashed. - `eventId` is sent as Nextdoor's `event_id` and the pixel ID as its `data_source_id`, so the same event from the Nextdoor pixel and from Zernio counts once. - `Purchase`, `Lead`, `CompleteRegistration` (`sign_up`), `AddToCart`, `InitiateCheckout`, `PageView`, `Search`, `ViewContent`, `AddToWishlist` and `Subscribe` map to Nextdoor's names; `custom_conversion_1` to `custom_conversion_10` pass through.  Needs ads access: included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_nextdoor_ads_credentials_request** | [**ConnectNextdoorAdsCredentialsRequest**](ConnectNextdoorAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectNextdoorAdsCredentials200Response**](connectNextdoorAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_open_ai_ads_credentials

> models::ConnectOpenAiAdsCredentials200Response connect_open_ai_ads_credentials(connect_open_ai_ads_credentials_request)
Connect an OpenAI Ads account

Connect an OpenAI Ads account using an API key from ChatGPT Ads Manager.  The key grants full campaign write access on OpenAI's side (OpenAI does not offer a read-only key scope).  Zernio uses it to:  - read ads and performance - create and manage campaigns you set up through Zernio (create, status, budget, and cancel)  Campaigns created directly in ChatGPT Ads Manager can still be managed there. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_open_ai_ads_credentials_request** | [**ConnectOpenAiAdsCredentialsRequest**](ConnectOpenAiAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectOpenAiAdsCredentials200Response**](connectOpenAIAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_outbrain_ads_credentials

> models::ConnectOutbrainAdsCredentials200Response connect_outbrain_ads_credentials(connect_outbrain_ads_credentials_request)
Connect an Outbrain marketer

Connect an Outbrain marketer by its marketer id from Outbrain Amplify. Outbrain's server-to-server pixel takes no credential, so nothing secret is stored and nothing is checked with Outbrain.  The account then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules). Each event needs the Outbrain click ID (`clickIds.ob_click_id`), which the campaign's Track box passes with `ob_click_id={{ob_click_id}}`.  Outbrain counts an event only when its name equals the name of an Event-Based Conversion in Amplify, case included. Rename events in the forwarding rule when they differ.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_outbrain_ads_credentials_request** | [**ConnectOutbrainAdsCredentialsRequest**](ConnectOutbrainAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectOutbrainAdsCredentials200Response**](connectOutbrainAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_paddle_credentials

> models::ConnectPaddleCredentials200Response connect_paddle_credentials(connect_paddle_credentials_request)
Connect a Paddle account

Connect Paddle Billing with an API key (Developer tools, Authentication) that has the Notification settings (write), Transactions (read) and Customers (read) permissions. A sandbox key connects the sandbox account.  Zernio checks the key, then registers its own webhook on the account and keeps the key and the webhook's signing secret encrypted. Disconnecting removes the webhook; connecting the same account again replaces both.  Paid sales and refunds are stored as `Purchase` events (source `paddle`) and counted in campaign results. They go to the ad platforms only once forwarding is turned on (`PATCH /v1/accounts/{accountId}/paddle-settings`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_paddle_credentials_request** | [**ConnectPaddleCredentialsRequest**](ConnectPaddleCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectPaddleCredentials200Response**](connectPaddleCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_quora_ads_credentials

> models::ConnectQuoraAdsCredentials200Response connect_quora_ads_credentials(connect_quora_ads_credentials_request)
Connect Quora Ads conversions

Connect a Quora Ads account with its Account ID and a Conversion API token from Quora Ads Manager (Conversion API tab, Generate Token). The token is stored encrypted.  - Quora cannot check a token without an event, so it is not checked here. A token Quora refuses later makes the connection ask to be reconnected.  The account then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules).  - Each event needs `clickIds.qclid`, the Quora click id of the ad click. The Quora pixel keeps it in the `quora_qclid` cookie. - `eventId` is sent as Quora's `event_id`, so the same event from the Quora pixel and from Zernio counts once. - `Lead` maps to `GenerateLead`; `Purchase`, `CompleteRegistration`, `ViewContent`, `Search`, `AddToCart`, `AddToWishlist`, `InitiateCheckout` and `AddPaymentInfo` keep their names; `Generic` and `AppInstall` pass through.  Needs ads access: included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_quora_ads_credentials_request** | [**ConnectQuoraAdsCredentialsRequest**](ConnectQuoraAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectQuoraAdsCredentials200Response**](connectQuoraAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_shopify_with_token

> models::ConnectShopifyWithToken200Response connect_shopify_with_token(connect_shopify_with_token_request)
Connect a Shopify store with a custom-app Admin token

Token-paste alternative to the OAuth flow: connect a store using the Admin API access token of a custom app the merchant created in their own Shopify admin.  The custom app is created under Settings → Apps and sales channels → Develop apps, with the `read_content`, `write_content`, `read_products` and `write_products` scopes.  Use this when the one-click OAuth connect is unavailable or when your users prefer not to install a third-party app on their store.  - The token is validated against the store before anything is saved. - Custom-app tokens do not expire. - Connecting the same profile to a store again replaces the stored token in place. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_shopify_with_token_request** | [**ConnectShopifyWithTokenRequest**](ConnectShopifyWithTokenRequest.md) |  | [required] |

### Return type

[**models::ConnectShopifyWithToken200Response**](connectShopifyWithToken_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_slack_channel

> connect_slack_channel(connect_slack_channel_request)
Connect a Slack channel

Finalize a Slack connect by creating the per-channel account. Served by a dedicated route, so it is not reachable through POST /v1/connect/{platform}. Send pendingDataToken for a first connect (the nonce from the OAuth redirect) or accountId to add another channel to a workspace already connected.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_slack_channel_request** | [**ConnectSlackChannelRequest**](ConnectSlackChannelRequest.md) |  | [required] |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_snapchat_ads_credentials

> models::ConnectSnapchatAdsCredentials200Response connect_snapchat_ads_credentials(connect_snapchat_ads_credentials_request)
Connect a Snapchat Ads pixel

Connect a Snap Pixel with its Pixel ID and a Conversions API token generated in Snapchat Ads Manager (Business Details, Conversions API Tokens, visible to Organization Admins).  Zernio checks the token against the pixel on Snap's validate endpoint before saving it. The account then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules). Connecting the same pixel again replaces its token.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_snapchat_ads_credentials_request** | [**ConnectSnapchatAdsCredentialsRequest**](ConnectSnapchatAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectSnapchatAdsCredentials200Response**](connectSnapchatAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_spotify_ads_credentials

> models::ConnectSpotifyAdsCredentials200Response connect_spotify_ads_credentials(connect_spotify_ads_credentials_request)
Connect Spotify Ads conversions

Connect a Spotify Ads Conversions API connection with its Connection ID and the long-lived access token Spotify Ads Manager generates for it (Events, Connect data source, Conversions API, Generate token; Business Admins only). The token is stored encrypted.  - Spotify cannot check a token without an event, and a new one can take 20 minutes to work, so it is not checked here. - Events Spotify refuses in the first 30 minutes are sent again. After that, a refused token makes the connection ask to be reconnected.  The account then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules).  - Each event needs `ipAddress`, an `email` or a `phone` (both sent SHA-256 hashed). - `eventId` is sent as Spotify's `event_id`, so the same event from the Spotify Pixel and from Zernio counts once. - `PageView`, `ViewContent`, `AddToCart`, `InitiateCheckout`, `Purchase`, `Lead` and `CompleteRegistration` map to Spotify's events; `CUSTOM_EVENT_1` to `CUSTOM_EVENT_5` pass through.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_spotify_ads_credentials_request** | [**ConnectSpotifyAdsCredentialsRequest**](ConnectSpotifyAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectSpotifyAdsCredentials200Response**](connectSpotifyAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_taboola_ads_credentials

> models::ConnectTaboolaAdsCredentials200Response connect_taboola_ads_credentials(connect_taboola_ads_credentials_request)
Connect a Taboola account

Connect a Taboola advertiser account by its numeric Account ID from Taboola Realize. Taboola's S2S postback takes no credential, so with the Account ID alone nothing secret is stored and nothing is checked with Taboola.  The account then receives the conversion events you forward to it (`POST /v1/events`, forwarding rules). Each event needs the Taboola click ID (`clickIds.tblci`).  Send `clientId` and `clientSecret` (the Backstage API credentials your Taboola account manager gives you) to also read the account's results. Zernio checks them with Taboola and stores them encrypted. Connecting again without them keeps the stored ones.  Zernio then reads spend, clicks, viewable impressions, conversions and conversion value per campaign and day into the ads analytics (`GET /v1/ads/campaigns`, `/v1/ads/tree`, `/v1/ads/performance` with `platform=taboola`).  The first read covers the last 90 days. Later reads, every 6 hours, re-read the last 30 days, because Taboola restates conversions for 30 days.  Taboola counts an event only when its name equals the Event Name of a conversion rule in Realize. Rename events in the forwarding rule when they differ.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_taboola_ads_credentials_request** | [**ConnectTaboolaAdsCredentialsRequest**](ConnectTaboolaAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectTaboolaAdsCredentials200Response**](connectTaboolaAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_trade_desk_ads_credentials

> models::ConnectTradeDeskAdsCredentials200Response connect_trade_desk_ads_credentials(connect_trade_desk_ads_credentials_request)
Connect a Trade Desk tracking tag

Connect a Trade Desk advertiser and the tracking tag your conversions count against, for the Real-Time Conversions API. The API takes no secret, so nothing secret is stored: get the Advertiser ID from Advertiser Preferences and ask your Trade Desk representative for a Real-Time Conversion tracking tag.  The Trade Desk does not check either id when it receives events, so a wrong id loses conversions silently: check the tag's conversions in The Trade Desk after the first sends. Connecting the same tag again replaces its advertiser.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_trade_desk_ads_credentials_request** | [**ConnectTradeDeskAdsCredentialsRequest**](ConnectTradeDeskAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectTradeDeskAdsCredentials200Response**](connectTradeDeskAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_trade_desk_ads_partner

> models::ConnectTradeDeskAdsPartner200Response connect_trade_desk_ads_partner(connect_trade_desk_ads_partner_request)
Connect a Trade Desk partner for ads management

Connects a Trade Desk partner with an API token for ads management. Sending conversions to a tracking tag is a separate connection: `POST /v1/connect/tradedesk-ads/credentials`.  Connects a Trade Desk partner with an API token. The Trade Desk has no OAuth: your Trade Desk account manager enables API access for your user, who then creates a token in the Partner Portal under Manage API Tokens.  Zernio lists the partner's advertisers with the token before saving anything. Each advertiser becomes an ad account of the connection (`GET /v1/ads/accounts`), and `adAccountIds` keeps only some of them. The token is stored encrypted and never returned.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_trade_desk_ads_partner_request** | [**ConnectTradeDeskAdsPartnerRequest**](ConnectTradeDeskAdsPartnerRequest.md) |  | [required] |

### Return type

[**models::ConnectTradeDeskAdsPartner200Response**](connectTradeDeskAdsPartner_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_webflow_with_site_token

> models::ConnectWebflowWithSiteToken200Response connect_webflow_with_site_token(connect_webflow_with_site_token_request)
Connect Webflow with a site API token

Connects one Webflow site using a site API token. Zernio checks the token's scopes, reads its site, and stores the token encrypted.  Create the token in the site's Site settings > Apps & integrations > API access, with Sites read-only and CMS read and write access.  ### What it supports  Webflow is a connect-only blog platform: each CMS collection with a rich text field is a blog in the Blogs API (`/v1/accounts/{accountId}/blogs`). It does not support social posts, inbox, analytics or ads.  - Publishing an article needs a site that has been published once. - Reconnecting the same site and profile updates the connection in place. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_webflow_with_site_token_request** | [**ConnectWebflowWithSiteTokenRequest**](ConnectWebflowWithSiteTokenRequest.md) |  | [required] |

### Return type

[**models::ConnectWebflowWithSiteToken200Response**](connectWebflowWithSiteToken_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_wechat_credentials

> models::ConnectWechatCredentials200Response connect_wechat_credentials(connect_wechat_credentials_request)
Connect WeChat Official Account

Connect a verified WeChat Official Account (Service Account) with its AppID and AppSecret (Weixin Official Accounts Platform > Settings and Development > Basic Configuration).  Before calling this, add every IP from GET /v1/connect/wechat/ip-whitelist to the account's API IP whitelist on the same page. WeChat refuses calls from any other IP, and this endpoint then returns 400 with code `wechat_ip_not_whitelisted`.  The response carries a Server URL, a Token and an EncodingAESKey. Paste them into Server Configuration on the same page, choose Safe mode for message encryption, and enable the configuration. Until then WeChat delivers nothing to Zernio.  Enabling Server Configuration turns off the auto-replies and menus set in the WeChat dashboard.  Reconnecting the same AppID on the same profile keeps the existing Token and EncodingAESKey, so nothing has to be pasted again. To get your userId for the state parameter, call GET /v1/users which includes a currentUserId field. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_wechat_credentials_request** | [**ConnectWechatCredentialsRequest**](ConnectWechatCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectWechatCredentials200Response**](connectWechatCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_whats_app_credentials

> models::ConnectWhatsAppCredentials200Response connect_whats_app_credentials(connect_whats_app_credentials_request)
Connect WhatsApp via credentials

Connect a WhatsApp Business Account by providing Meta credentials directly. This is the headless alternative to the Embedded Signup browser flow.  ### Getting the credentials  1. Go to Meta Business Suite (business.facebook.com) 2. Create or select a WhatsApp Business Account 3. In Business Settings > System Users, create a System User 4. Assign it the whatsapp_business_management and whatsapp_business_messaging permissions 5. Generate a permanent access token 6. Get the WABA ID from WhatsApp Manager > Account Tools > Phone Numbers 7. Get the Phone Number ID from the same page (click on the number)  ### Warning: webhook delivery moves to Zernio  Zernio requests a callback override for your Meta app's subscription to this WABA. Once it succeeds, events for this WABA go to Zernio immediately and stop reaching that app's previous callback.  Do not unsubscribe your app from the WABA afterward: that also cuts off Zernio's delivery, and recovery requires calling this endpoint again. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_whats_app_credentials_request** | [**ConnectWhatsAppCredentialsRequest**](ConnectWhatsAppCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectWhatsAppCredentials200Response**](connectWhatsAppCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_whats_app_embedded_signup

> models::ConnectWhatsAppEmbeddedSignup200Response connect_whats_app_embedded_signup(connect_whats_app_embedded_signup_request, x_connect_token)
Connect WhatsApp from Embedded Signup

Exchange the authorization code Meta's Embedded Signup popup returned.  This is the call the Zernio-hosted signup page makes after the popup closes (`GET /v1/connect/whatsapp?signup=hosted`). It sends the `wabaId` and `phoneNumberId` Meta reported, so exactly the chosen number is connected. When both are omitted, the first number the token can see is used.  The code never passes through a `redirect_uri`, so `POST /v1/connect/{platform}` cannot accept it.  Authenticates with an API key, or with the connect token the hosted flow issues (`X-Connect-Token` header). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_whats_app_embedded_signup_request** | [**ConnectWhatsAppEmbeddedSignupRequest**](ConnectWhatsAppEmbeddedSignupRequest.md) |  | [required] |
**x_connect_token** | Option<**String**> | Connect token issued by the hosted signup flow, accepted instead of an API key. |  |

### Return type

[**models::ConnectWhatsAppEmbeddedSignup200Response**](connectWhatsAppEmbeddedSignup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_whop_ads_credentials

> models::ConnectWhopAdsCredentials200Response connect_whop_ads_credentials(connect_whop_ads_credentials_request)
Connect a Whop account

Connect a Whop account with an Account API key from the Whop dashboard (Developer > API keys). The key only has to be able to read its own account: Zernio calls `GET /accounts/me` once to learn the account id (`biz_...`) and name, then stores the key.  The connection unlocks the Whop Pixel through the tracking-tags API: the account id is the pixel, so `GET /v1/accounts/{accountId}/tracking-tags` lists it and `POST .../tracking-tags/{biz_...}/install` puts it on a Shopify store or WordPress site. Whop campaigns are not managed through Zernio. One Whop account per profile.  It also counts Whop sales: when the key has the `developer:manage_webhook` permission, Zernio registers its own webhook on the account (`payment.succeeded`, `refund.created`, `refund.updated`) and keeps its signing secret encrypted. Disconnecting removes the webhook.  Payments and refunds are stored as `Purchase` events (source `whop`) and go to the ad platforms once forwarding is turned on (`PATCH /v1/accounts/{accountId}/whop-settings`). A key without the permission still connects, with `salesWebhookRegistered: false`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_whop_ads_credentials_request** | [**ConnectWhopAdsCredentialsRequest**](ConnectWhopAdsCredentialsRequest.md) |  | [required] |

### Return type

[**models::ConnectWhopAdsCredentials200Response**](connectWhopAdsCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_word_press_with_application_password

> models::ConnectWordPressWithApplicationPassword200Response connect_word_press_with_application_password(connect_word_press_with_application_password_request)
Connect self-hosted WordPress with an application password

Connects one self-hosted WordPress site using a WordPress username and application password.  - `siteUrl` must use HTTPS and may include the path where WordPress is installed. - Create an application password in the WordPress user's profile; do not send the user's login password.  Zernio discovers the REST API, verifies the credentials and required post/media/taxonomy capabilities, then stores the password encrypted.  Reconnecting the same site and profile updates the connection in place. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**connect_word_press_with_application_password_request** | [**ConnectWordPressWithApplicationPasswordRequest**](ConnectWordPressWithApplicationPasswordRequest.md) |  | [required] |

### Return type

[**models::ConnectWordPressWithApplicationPassword200Response**](connectWordPressWithApplicationPassword_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_connect_custom_domain

> models::CreateConnectCustomDomain201Response create_connect_custom_domain(create_connect_custom_domain_request)
Add a custom domain

Adds a subdomain you control. The answer lists the two DNS records to add at your DNS provider: a CNAME that points the subdomain at Zernio and a TXT record that proves it is yours.  Nothing is registered until the TXT record is found; then the certificate is issued and `status` turns `active`, usually within minutes.  Connect links only move to the domain once it is active and `connectEnabled` is true. Requires the workspace settings permission (owner or admin).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_connect_custom_domain_request** | [**CreateConnectCustomDomainRequest**](CreateConnectCustomDomainRequest.md) |  | [required] |

### Return type

[**models::CreateConnectCustomDomain201Response**](createConnectCustomDomain_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_google_business_location

> models::CreateGoogleBusinessLocation200Response create_google_business_location(account_id, create_google_business_location_request, idempotency_key)
Create Google Business Profile location

Creates a Google Business Profile listing under the Google account of this Zernio account and attaches it to this account, so verification, details, posts and reviews work on it right away.  Only for an account with no location yet (connected with `allowNoLocation`). If the account already has a location, the request is rejected with 409 and nothing is created.  Search first with `POST /v1/accounts/{accountId}/gmb-locations/search` to avoid duplicating an existing listing, and pick `primaryCategory` from `GET /v1/accounts/{accountId}/gmb-categories`.  Required by Google: `title`, `languageCode` (immutable once set) and `primaryCategory`. At least one of `storefrontAddress` or `serviceArea` is required. When `storefrontAddress` is absent, at least one of `phone` or `websiteUri` is required. Both rules are checked before Google is called and a violation returns 400 naming the field.  Set `validateOnly` to check the request with Google without creating anything: the response carries the would-be `location` and nothing is attached.  A new listing is not on Google Maps until it is verified. `voiceOfMerchantState.hasVoiceOfMerchant` is `false` after creation; start verification with the `gmb-verifications` endpoints. `voiceOfMerchantState` is `null` if Google could not return it, and the listing was still created.  If Google creates the listing but it cannot be attached, the error message names the created `locations/<id>`; attach it with `PUT /v1/accounts/{accountId}/gmb-locations`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**create_google_business_location_request** | [**CreateGoogleBusinessLocationRequest**](CreateGoogleBusinessLocationRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::CreateGoogleBusinessLocation200Response**](createGoogleBusinessLocation_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_google_org_connection

> models::CreateGoogleOrgConnection201Response create_google_org_connection(create_google_org_connection_request)
Start a Google Workspace organization connection

Creates an organization connection for a Google Workspace domain. A super admin then delegates Zernio's client ID with the returned scopes, and you add mailboxes without each user signing in.  ### Flow  1. Add `setup.dnsRecord` (a TXT record) to the domain. It proves the domain's owner set up this connection. 2. A super admin adds `setup.clientId` with `setup.scopes` under domain-wide delegation in the Admin console. 3. Call `POST /v1/org-connections/{orgConnectionId}/verify` with any mailbox in the domain. 4. Add mailboxes with `POST /v1/org-connections/{orgConnectionId}/mailboxes`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_google_org_connection_request** | [**CreateGoogleOrgConnectionRequest**](CreateGoogleOrgConnectionRequest.md) |  | [required] |

### Return type

[**models::CreateGoogleOrgConnection201Response**](createGoogleOrgConnection_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_microsoft_org_connection

> models::CreateGoogleOrgConnection201Response create_microsoft_org_connection(create_microsoft_org_connection_request)
Start a Microsoft 365 organization connection

Creates an organization connection for a Microsoft 365 tenant. An administrator opens `setup.adminConsentUrl` and approves Zernio's application permissions once, then you add mailboxes without each user signing in.  After consent Microsoft sends the administrator to `redirectUrl` with `orgConnectionId`, `status` (`active`, `pending` or `denied`) and `tenant`.  Application permissions reach every mailbox in the tenant. Administrators can scope them with an Exchange Online application access policy or RBAC for Applications. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_microsoft_org_connection_request** | [**CreateMicrosoftOrgConnectionRequest**](CreateMicrosoftOrgConnectionRequest.md) |  | [required] |

### Return type

[**models::CreateGoogleOrgConnection201Response**](createGoogleOrgConnection_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_o_auth_app

> models::CreateOAuthApp201Response create_o_auth_app(create_o_auth_app_request)
Add an OAuth app

Saves your app's client ID and secret for a platform.  The keys are checked with the platform first:  - Keys it rejects return 400 OAUTH_APP_KEYS_REJECTED and are not saved. - Keys it could not check are saved with status `unchecked`.  Allow the returned `redirectUri` in your app's settings on the platform before connecting.  Only the account owner or a full-access team member can add apps, and not with a profile-scoped API key. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_o_auth_app_request** | [**CreateOAuthAppRequest**](CreateOAuthAppRequest.md) |  | [required] |

### Return type

[**models::CreateOAuthApp201Response**](createOAuthApp_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_pinterest_board

> models::CreatePinterestBoard201Response create_pinterest_board(account_id, create_pinterest_board_request)
Create Pinterest board

Creates a new board on the connected Pinterest account. The returned board ID can be used immediately as `platformSpecificData.boardId` when creating a Pinterest post.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**create_pinterest_board_request** | [**CreatePinterestBoardRequest**](CreatePinterestBoardRequest.md) |  | [required] |

### Return type

[**models::CreatePinterestBoard201Response**](createPinterestBoard_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_platform_invite

> models::CreatePlatformInvite200Response create_platform_invite(create_platform_invite_request)
Create a connect link

Create a single-use link that lets someone else connect their account to one of your profiles, without a Zernio login.  For Instagram, choose how they sign in with loginMethod. With facebook_login they sign in with Facebook and pick the Page linked to their Instagram account. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_platform_invite_request** | [**CreatePlatformInviteRequest**](CreatePlatformInviteRequest.md) |  | [required] |

### Return type

[**models::CreatePlatformInvite200Response**](createPlatformInvite_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_youtube_playlist

> models::CreateYoutubePlaylist201Response create_youtube_playlist(account_id, create_youtube_playlist_request)
Create YouTube playlist

Creates an empty playlist on the connected YouTube channel. Requires a title; privacy defaults to private.  Returns the same playlist shape as the list endpoint. Pass the returned playlist.id as platformSpecificData.playlistId when publishing a video. Does not change the account's default playlist.  ### Requirements and cost  - Requires the youtube or youtube.force-ssl OAuth scope. - Costs 50 YouTube quota units.  ### Retries  This operation is not idempotent and is not automatically retried. Repeating a request can create another playlist, including after a timeout. List playlists before retrying an ambiguous failure.  ### Official series  Official series settings are not exposed by YouTube's public API and must be enabled manually in YouTube's desktop playlist settings. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**create_youtube_playlist_request** | [**CreateYoutubePlaylistRequest**](CreateYoutubePlaylistRequest.md) |  | [required] |

### Return type

[**models::CreateYoutubePlaylist201Response**](createYoutubePlaylist_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_connect_custom_domain

> delete_connect_custom_domain(domain_id)
Remove a custom domain

Removes the domain and its certificate. New connect links open on zernio.com again and links already sent on the domain stop working; you can then delete both DNS records. Requires the workspace settings permission (owner or admin).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**domain_id** | **String** | The custom domain's id. | [required] |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_o_auth_app

> models::DeleteOAuthApp200Response delete_o_auth_app(app_id, confirm)
Remove an OAuth app

Removes the app. Accounts connected through it can no longer refresh their tokens, so when any are connected the call returns 409 OAUTH_APP_IN_USE with `details.accountCount` unless `confirm=true` is passed. With confirm, those accounts are marked as needing reconnection and each fires `account.disconnected`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**confirm** | Option<**bool**> |  |  |[default to false]

### Return type

[**models::DeleteOAuthApp200Response**](deleteOAuthApp_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_org_connection

> models::DeleteOrgConnection200Response delete_org_connection(org_connection_id)
Delete an organization connection

Deletes the connection. Mailboxes added from it stay on the profile and answer `401` `reconnect_required` until you disconnect them or connect them another way.  `mailboxAccountIds` lists them. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_connection_id** | **String** |  | [required] |

### Return type

[**models::DeleteOrgConnection200Response**](deleteOrgConnection_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_amazon_ads_connect_url

> models::GetAmazonAdsConnectUrl200Response get_amazon_ads_connect_url(profile_id, redirect_url, reconnect_account_id, region)
Get Amazon Ads OAuth connect URL

Starts Login with Amazon for Amazon Ads (scope `advertising::campaign_management`). The Amazon login becomes an account with platform `amazonads`.  Every seller and vendor advertiser profile it reaches, in the NA, EU and FE regions, is an ad account (`GET /v1/ads/accounts`) and a conversions destination (`GET /v1/ads/conversions/destinations`).  Pass `region` so the user signs in on their own region's Amazon consent page; the connection still reaches the profiles of every region.  Errors on the redirect: `amazonads_no_profiles` (the login reaches no advertiser), `amazonads_no_refresh_token`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme. |  |
**reconnect_account_id** | Option<**String**> | Zernio account ID of the Amazon Ads account being reconnected. |  |
**region** | Option<**String**> | Amazon region whose consent page the user signs in on: NA (amazon.com), EU (Europe, Middle East, India) or FE (Japan, Australia, Singapore). |  |[default to NA]

### Return type

[**models::GetAmazonAdsConnectUrl200Response**](getAmazonAdsConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_campaign_manager_connect_url

> models::GetGoogleAnalyticsConnectUrl200Response get_campaign_manager_connect_url(profile_id, redirect_url, reconnect_account_id)
Get Campaign Manager 360 OAuth connect URL

Starts Google OAuth for Campaign Manager 360 (Floodlight). Each connected CM360 user profile becomes an account with platform `campaignmanager360`; it receives the conversions you forward to its Floodlight activities and does not post.  Requested scopes:  - `https://www.googleapis.com/auth/datamanager`: conversions go through Google's Data Manager API. - `https://www.googleapis.com/auth/dfatrafficking`: only to list advertisers and Floodlight activities; Campaign Manager has no read-only trafficking scope. - `https://www.googleapis.com/auth/dfareporting`: to read the standard and Floodlight reports. Accounts connected before Campaign Manager 360 reports launched lack it and must reconnect once to read reports. `metadata.campaignmanager360.reportsEnabled` says whether an account has it.  ### Flow  Redirect the user to `authUrl`.  - **One CM360 user profile:** Zernio connects it and redirects to `redirect_url` (or the dashboard) with `connected=campaignmanager360`, `profileId`, `accountId` and `username`. - **Several:** the user first picks one on a Zernio-hosted page, which then redirects the same way.  Then list the Floodlight activities with `GET /v1/ads/conversions/destinations?accountId=...`.  ### Your own picker  Add `headless=true` to `redirect_url`. Zernio then redirects there with `step=select_profile`, `profileId`, `platform=campaignmanager360` and a `pendingDataToken` for `GET /v1/connect/campaignmanager360/profiles` and `POST /v1/connect/campaignmanager360/select-profile`.  ### Errors  On failure the redirect carries `error`, `platform=campaignmanager360` and `error_message`. Errors include:  - `campaignmanager360_scope_missing`: the user unticked the conversions or the Floodlight permission. - `campaignmanager360_no_profiles`: the Google account has no Campaign Manager 360 user profile. - `campaignmanager360_no_refresh_token`: Google returned no refresh token; connect again. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | Zernio account ID of the Campaign Manager 360 account being reconnected. Picking a different CM360 profile then fails instead of adding a second account. |  |

### Return type

[**models::GetGoogleAnalyticsConnectUrl200Response**](getGoogleAnalyticsConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_connect_custom_domain

> models::CreateConnectCustomDomain201Response get_connect_custom_domain(domain_id)
Get a custom domain

The custom domain with its status and DNS records.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**domain_id** | **String** | The custom domain's id. | [required] |

### Return type

[**models::CreateConnectCustomDomain201Response**](createConnectCustomDomain_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_connect_handoff

> models::ConnectHandoff get_connect_handoff(handoff_id)
Get a phone handoff

Shows where a connect started with `handoff=true` on `GET /v1/connect/{platform}` stands.  ### States  - `waiting`: until the QR code is scanned - `opened`: the phone opened it - `connected`: with the new accounts - `failed`: with the error the flow ended on (the same `error` codes as the redirect flow) - `expired`: nobody opened the QR code within its 30 minutes  ### Polling  Poll it every 2 to 5 seconds while your QR code is shown, and stop once it is `connected`, `failed` or `expired`.  It is readable for 60 minutes after it was created, then 404. A handoff created by another workspace is also 404. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**handoff_id** | **uuid::Uuid** | `handoff.id` from the connect response. | [required] |

### Return type

[**models::ConnectHandoff**](ConnectHandoff.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_connect_url

> models::GetConnectUrl200Response get_connect_url(platform, profile_id, reconnect_account_id, oauth_app_id, purpose, expected_platform_user_id, expected_username, expected_phone_number, force_reauth, allow_no_location, redirect_url, scopes, login_hint, headless, login_method, onboarding, signup, brand_name, primary_color, welcome, welcome_theme, logo_url, language, handoff)
Get OAuth connect URL

Initiate an OAuth connection flow. Returns an authUrl to redirect the user to.  **X on prepaid-balance billing:** connecting is free, but every X post is paid from the balance ($0.015, or $0.20 with a link). At a $0 balance, POST /v1/posts to X returns 402 `insufficient_balance` (or waits for funds when scheduled), so fund the balance before the first post.  ### Modes  - Standard flow: Zernio hosts the selection UI, then redirects to your redirect_url. - Headless mode (headless=true): user is redirected to your redirect_url with OAuth data for custom UI. Use the platform-specific selection endpoints to complete.  ### Several accounts per platform  A profile can hold several accounts of the same platform. Connecting a different account adds it as a new account, and reconnecting the SAME account keeps it and all of its history.  Ads connections stay one per profile.  On a legacy plan limited to N profiles, a new account is refused with 403 `platform_account_limit` once N accounts of its platform are connected.  ### TikTok  Every connection now goes through the TikTok for Business app.  An authorization that leaves out a permission the connected account needs changes nothing at all and comes back as `missing_tiktok_permissions`. Connect again and accept every permission on TikTok's screen. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** | Social media platform to connect. `snapchat` is a closed beta with no public release date: it returns 403 `PLATFORM_BETA_RESTRICTED` until the account is approved. | [required] |
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). For WhatsApp, a Zernio-provisioned number can only be connected on the profile it was provisioned to; connecting from any other profile is rejected with a 409. | [required] |
**reconnect_account_id** | Option<**String**> | Refresh this existing account: a Zernio account id of the same platform on this profile (otherwise 400).  The OAuth callback and the selection endpoints (select-page, select-organization, select-board, select-location, Instagram and Snapchat selection) refuse with `reconnect_account_mismatch` a login that would write to a different account of the platform on this profile instead of this one.  In headless mode the marker travels in the redirect_url we hand you, so pass that URL back unchanged to the selection endpoint. On X it counts toward the OAuth state limit described under redirect_url.  |  |
**oauth_app_id** | Option<**String**> | Connect through one of your own OAuth apps (see /v1/connect/oauth-apps), so the consent screen shows your app and the platform's limits are your app's. Without it the connect runs on Zernio's app, whatever apps the workspace has saved.  - Only platforms listed in `platforms` of GET /v1/connect/oauth-apps accept an app. Any other returns 400, and so do ads connects (`adsConnect=true` in the redirect URL). - Connects that end on a destination picker also return 400, except Facebook Pages, Google Business locations, Pinterest boards and Snapchat public profiles (Instagram through Facebook Login, for example). - A LinkedIn connect through an app saves the member's own profile: organization pages, and mention lookups, stay on Zernio's app. - The connect requests the app's `scopeAreas`. `scopes` may narrow them but not add an area the app does not enable (400). - If the user does not grant every requested area, the account still connects and the redirect carries `missing_permissions=<areas>` (the headless POST returns `missingPermissions`). - A Microsoft login that connected with `email` or `calendar` but has no Exchange Online mailbox still connects (files work), and the redirect carries `mailboxNotice=mailbox_not_available`. Mail and calendar requests then answer 412 `mailbox_not_available`. - If the platform refuses a permission your app is not approved for, the redirect carries `error=oauth_app_scope_not_allowed`.  The account remembers the app, and token refresh, publishing and inbox run on it. Reconnecting through another app, or without one, moves the account to that app.  |  |
**purpose** | Option<**String**> | Connect the account for notifications only. Slack and Telegram only: `GET /v1/connect/{platform}` returns 400 for any other platform, and other platforms' own connect endpoints ignore it.  The account is free, receives Zernio notifications, and cannot publish. To publish with it, connect it again without `purpose`. Refused with 400 when the channel or chat is already connected for publishing: connect a separate one for notifications.  |  |
**expected_platform_user_id** | Option<**String**> | Only connect if the login lands on this platform account. Any other account ends the flow with `error=account_mismatch` (a 409 `account_mismatch` on POST /v1/connect/instagram/select-account) and nothing is written.  Compared with every id the platform reports for the authorized account:  - Any platform: the `platformUserId` of a Zernio account on this platform. - Instagram: either the app-scoped id or the professional account id (`metadata.instagramScopedId`, the `17841...` id that Facebook Login accounts hold as platformUserId). - TikTok: open_ids are app-scoped, so an id from your own TikTok app never matches. Use expectedUsername there.  Honoured by the OAuth callback (every platform that connects without a selection step, Instagram Login included) and by the Instagram selection step. On the other selection endpoints you choose the destination yourself.  In headless mode the marker travels in the redirect_url we hand you, so pass that URL back unchanged. On X it counts toward the OAuth state limit described under redirect_url.  |  |
**expected_username** | Option<**String**> | Only connect if the authorized account's handle is this one (case-insensitive, a leading @ is ignored). Otherwise the flow ends with `error=account_mismatch` and `error_message` naming the handle that was authorized, and nothing is written.  Same coverage and transport as expectedPlatformUserId; when both are sent, both must match. Use this on a first connection, where you hold the handle the user typed but no Zernio id yet.  |  |
**expected_phone_number** | Option<**String**> | WhatsApp with `signup=hosted` only; ignored on other flows. The number (E.164) the user must connect. If they pick a different number in Meta's popup, the hosted page ends with a 409 `NUMBER_MISMATCH` naming the number they picked, and nothing is saved.  The full international number is compared, country code included. A number that differs only in its country code, or shares only its last digits, is a mismatch.  The only spellings treated as the same number are national re-spellings of one line, such as a Brazilian mobile with or without its ninth digit, or a Mexican mobile with or without the `1` after `+52`.  The pin is held server-side on the connect token, not in the hosted page URL, so removing it from the URL does not lift it.  It is also enforced on late completions: when the browser closes before the signup finishes, Zernio only connects the number in the background if it matches.  Use it to reconnect a known number safely. For a number bought from Zernio, the hosted page already expects that number and this value is ignored.  |  |
**force_reauth** | Option<**bool**> | Instagram Login only (the default loginMethod); ignored elsewhere. Makes Instagram show its login page and ask for the credentials of the account to connect, even when another Instagram account is logged in on the device or app. Also hides the Facebook login option on that page.  Use it when the person connecting manages several Instagram accounts on one phone: otherwise Instagram logs in, and converts to a professional account, whichever account is active, before any consent screen. Pair it with expectedUsername to also refuse a wrong account at the end.  |  |[default to false]
**allow_no_location** | Option<**bool**> | Google Business only (`platform=googlebusiness`); any other platform answers 400. Lets a Google account with no Business Profile location finish the connect instead of ending with `error=no_google_locations`.  The selection step (`step=select_location`, or the hosted page) then lists no locations. Call `POST /v1/connect/googlebusiness/select-location` without `locationId` or `locations` to connect the account with no location (`needsLocation: true`).  Without it, a sign-in that lists no location still ends with `no_google_locations`. The marker travels in the redirect_url we hand you, so pass that URL back unchanged in headless mode.  |  |[default to false]
**redirect_url** | Option<**String**> | Your custom redirect URL after the connection completes. It MUST be an absolute http(s) URL or a custom app scheme for mobile deeplinks (e.g. myapp://callback). A relative path is rejected with 400 `INVALID_REDIRECT_URL`.  Redirects go straight to your `redirect_url` (both `http(s)` URLs and custom app schemes like `myapp://callback`) with the parameters below appended.  **X (twitter) length limit:** X caps the OAuth `state` at 500 characters and `redirect_url` travels directly inside it. Its URL-encoded form must be at most 258 characters for API callers, 310 for dashboard sessions.  In headless mode the appended `headless=true` counts toward that limit. A longer URL is rejected with 400 `INVALID_REDIRECT_URL`, naming how much to trim.  **Success params** are appended with the URL API, so an existing query string is preserved:  - Standard mode: connected={platform}&profileId=X&accountId=Y&username=Z. - X on prepaid-balance billing at a $0 balance: `billingNotice=x_balance_required` is added. The account is connected, but X posts wait or are refused (402 `insufficient_balance`) until the balance is funded. - The login landed on an account the profile already had connected, on a connect that named none (no `reconnectAccountId`, `expectedUsername` or `expectedPlatformUserId`): `accountNotice=already_connected` is added. No new account was added: `accountId` is that account, with its connection refreshed. - Platforms sign in whoever is logged in on the device, so to connect a different account the user logs out of the platform first, or uses a private window. On Instagram Login, `forceReauth=true` asks for the credentials of the account to connect instead. - Headless mode: OAuth data params for platforms requiring selection (e.g. LinkedIn orgs, Facebook pages). If no selection is needed, the account is created directly and the redirect includes accountId.  **Failure params:** the browser goes to the same redirect_url with `error` and `platform` appended (always present). `error_message`, `is_user_fixable`, `reason`, `dashboard_url`, `missing_scopes`, `error_reason` and the `platform_error*` params are conditional: treat them as optional.  An error Instagram shows on its own page never reaches redirect_url, for example when the user cancels the switch to a professional account. If no redirect arrives in time, offer a retry with a new connect URL.  Your own query params are kept on every redirect, but ours overwrite one of yours with the same name. On an error redirect we remove the internal `headless`, `adsConnect`, `adsScope`, `reconnectAccountId`, `expectedPlatformUserId` and `expectedUsername` markers added during the flow.  **Correlation** params appear on every redirect from an OAuth callback (success and failure) and on the `redirect_url` returned by the selection endpoints such as POST /v1/connect/facebook/select-page:  - `request_id`: the id we log that request under. Quote it when reporting a problem. - `stage`: where the flow ended. `authorize` = the platform's consent dialog returned an error or denial instead of a code. `callback` = we processed the returned code (success, a selection step, or a failure). - `stage` = `select_page`: the destination-selection endpoint (page, account, organization, board, location, profile or phone number) completed it.  **Error details:**  - `oauth_denied`: carries `error_message` and, when the platform sent them, its own `platform_error` (e.g. `access_denied`), `platform_error_reason` (e.g. `user_denied`) and `platform_error_description` (truncated to 500 characters). `is_user_fixable=true` when the platform reported that the user cancelled or declined. - `no_facebook_pages`: comes with `is_user_fixable=true`, an `error_message` telling the user to click \"Edit previous settings\" in Meta's dialog and tick the Page (or create one), and `error_reason` when Meta's token debug answered (values below). - `code_already_redeemed`: an earlier request already processed this authorization code and its result could not be replayed (a repeat from the same client gets that result instead). Not a failure: check GET /v1/accounts or wait for the `account.connected` webhook. - `missing_google_permissions` (YouTube, Google Business and Google Ads): the user unchecked permissions on Google's consent screen. Always with `is_user_fixable=true`. When Google reported granted scopes, `missing_scopes` lists the requested scopes not granted (comma-separated). Ask the user to connect again keeping every permission checked. - `no_youtube_channel`: Google authorized the account but it has no YouTube channel we can connect. Always with `is_user_fixable=true` and an `error_message`. - `account_suspended`: the account owner is on a hold, so no account can be connected until it is lifted. Connecting again does not help. - `platform_account_limit`: a legacy plan limited to N profiles already has N accounts of this platform connected. - `oauth_app_unavailable`: the connect named one of your own OAuth apps (`oauthAppId`) that can no longer be used. Comes with `is_user_fixable=true` and an `error_message`. - `oauth_app_scope_not_allowed`: the platform refused a requested scope for your own OAuth app (`invalid_scope`). Ask for fewer scopes or get the app approved for them.  Usual causes of `no_youtube_channel`: the user picked their personal Google identity instead of the Brand Account in Google's account chooser, they only have YouTube Studio access (not Brand Account owner or manager), or the account has no channel yet.  `error_reason` values for `no_facebook_pages`:  - `pages_permission_declined`: the user declined the pages_show_list permission. - `no_pages_granted`: the permission was granted with no Page ticked. Meta reports a user who manages no Page the same way, so this covers both. - `granted_pages_not_listed`: Pages were ticked but Meta listed none the user can manage, and a direct read of each ticked Page returned no access token.  **Headless `userProfile`:** on headless Facebook success (`step=select_page`) and headless Instagram `facebook_login` success (`step=select_account`), `userProfile` is JSON percent-encoded once before being set as a query param, so it is encoded twice on the wire.  After your framework decodes the query string once, run one more decodeURIComponent (or equivalent), then JSON.parse it. `tempToken` and `connect_token` are plain values.  **Error values.** This list is NOT exhaustive and new values may be added at any time: treat an unrecognized value as a generic failure rather than matching exhaustively. Existing values are not renamed or removed without notice.  - OAuth and callback: `oauth_denied`, `invalid_callback`, `invalid_state`, `unsupported_platform`, `connection_failed`, `internal_error`, `token_exchange_failed`, `byok_config_error`, `personal_account_not_supported`, `missing_google_permissions`, `missing_tiktok_permissions`, `platform_requires_destination`, `reconnect_account_mismatch`, `account_mismatch`, `instagram_login_method_mismatch`, `invalid_request`, `code_already_redeemed`, `oauth_app_unavailable`, `oauth_app_scope_not_allowed`. - Access and limits: `profile_not_found`, `invalid_profile_id`, `access_denied`, `account_suspended`, `account_limit_exceeded`, `platform_account_limit`, `profile_limit_exceeded`, `payment_required`. - Destination selection: `no_facebook_pages`, `facebook_pages_error`, `no_google_locations`, `google_locations_error`, `google_permission_denied`, `no_snapchat_public_profiles`, `snapchat_profiles_error`, `no_youtube_channel`, `discord_no_guild`, `slack_no_team`. - WhatsApp: `whatsapp_error`, `one_whatsapp_per_profile`, `whatsapp_number_already_connected`, `whatsapp_number_pinned_to_profile`, `whatsapp_coexistence_not_registered`, `connection_cancelled`. - Google Ads (platform=googleads): `google_ads_auth_failed`, `google_ads_invalid_state`, `google_ads_access_denied`, `google_ads_config_error`, `google_ads_token_failed`, `google_ads_quota_exhausted`, `google_ads_no_ad_accounts`, `google_ads_callback_error`. - TikTok Ads (platform=tiktokads): `tiktok_ads_auth_failed`, `tiktok_ads_invalid_state`, `tiktok_ads_access_denied`, `tiktok_ads_config_error`, `tiktok_ads_token_failed`, `tiktok_ads_account_not_found`, `tiktok_ads_callback_error`. - X Ads (platform=xads): `x_ads_denied`, `x_ads_auth_failed`, `x_ads_config_error`, `x_ads_account_not_found`, `x_ads_state_error`, `x_ads_token_failed`, `x_ads_token_missing`, `x_ads_callback_error`. - Reddit Ads (platform=redditads): `reddit_ads_auth_failed`, `reddit_ads_invalid_state`, `reddit_ads_access_denied`, `reddit_ads_scope_not_granted`, `reddit_ads_no_ad_accounts`, `reddit_ads_callback_error`. - Microsoft Ads (platform=microsoftads): `microsoft_ads_auth_failed`, `microsoft_ads_invalid_state`, `microsoft_ads_access_denied`, `microsoft_ads_scope_not_granted`, `microsoft_ads_unknown_user`, `microsoft_ads_no_ad_accounts`, `microsoft_ads_callback_error`. - Snapchat Ads (platform=snapchatads): `snapchat_ads_auth_failed`, `snapchat_ads_invalid_state`, `snapchat_ads_access_denied`, `snapchat_ads_no_ad_accounts`, `snapchat_ads_callback_error`. - Shopify (platform=shopify): `shopify_auth_failed`, `shopify_config_error`, `shopify_invalid_state`, `shopify_invalid_hmac`, `shopify_invalid_shop`, `shopify_missing_scopes`, `shopify_callback_error`.  Notes:  1. On this endpoint every upstream OAuth error collapses into `oauth_denied`, with the provider's values in the `platform_error*` params. The dedicated ads flows differ: they use their own denial slugs, and `google_ads_auth_failed` and `tiktok_ads_auth_failed` may carry the provider's raw error string in `error_message`. 2. On the tiktok and twitter ads flows `platform` carries the ads platform id (`tiktokads`, `xads`), not the value in the request path. The googleads, redditads, microsoftads, snapchatads and shopify flows report `googleads`, `redditads`, `microsoftads`, `snapchatads` and `shopify`. 3. `missing_tiktok_permissions`: the TikTok authorization left out a permission the already-connected account needs, so nothing changed and it keeps working as before. User-fixable: connect again and accept every permission on TikTok's screen. 4. `instagram_login_method_mismatch`: an Instagram Login authorization landed on a profile whose Instagram account is connected through Facebook Login, so nothing changed. To refresh it, connect again with `loginMethod=facebook_login`. To move it to Instagram Login, disconnect it first.  |  |
**scopes** | Option<**String**> | Comma-separated permission areas to request instead of the platform's full permission set.  **Values:** `read` (the read-only preset, below), or `posting`, `analytics`, `comments`, `messaging`, `comments_read`, `messaging_read`, `ads`, `ads_read`; on google and microsoft, `email`, `calendar`, `files`, `contacts`, `directory`; on microsoft only, `shared_mailboxes`. `directory` adds people search (Google: `directory.readonly` and `contacts.other.readonly`; Microsoft: `People.Read` and `User.ReadBasic.All`).  `shared_mailboxes` (Microsoft only) adds `Mail.ReadWrite.Shared` and `Mail.Send.Shared`, so the account can add shared mailboxes it has access to with `POST /v1/email/shared-mailboxes`. Pass it next to `email`. To add it to a connected account, reconnect with `scopes=email,shared_mailboxes`.  **Default:** omit it (what the dashboard does) to request everything the platform supports. Google and microsoft REQUIRE it (400 `INVALID_FIELD_VALUE` when absent) because their consent screens are reviewed per area.  When present, the consent dialog asks only for the scopes behind those areas, plus the scopes every connection needs (identity, token refresh, listing the pages, organizations or channels the user picks from).  - Scopes never asked for are absent from the account's `permissions`. The account keeps the requested areas in `scopeAreas`. - The health endpoints judge the account against those areas: an area never asked for reads `not_requested` and does not make it unhealthy, so an `analytics`-only account reports `canPost: false` with `status: healthy`. - A `posting`-only account cannot read analytics or the inbox until reconnected with more areas. - First comments need `comments`: a `posting`-only account publishes the post and skips the first comment. - Scopes in none of the areas (X likes, bookmarks and follows, Pinterest ads-only extras) are requested only when the parameter is omitted.  **Supported on** facebook, instagram (both login methods), linkedin, twitter, tiktok, youtube, threads, reddit, pinterest, googlebusiness and slack (via `GET /v1/connect/slack`).  **Rejected** with 400 `INVALID_FIELD_VALUE` (`param: scopes`) on bluesky, telegram, discord, snapchat and whatsapp (their dialog cannot be reduced), and for an empty list or an unknown area. Bluesky, Discord and Snapchat still take `read`, `comments_read` and `messaging_read` (see Read-only accounts); Telegram and WhatsApp have no read-only option yet.  **Read-only accounts.** `scopes=read` connects the account read-only. It expands to `analytics,comments_read,messaging_read`.  - `comments_read` and `messaging_read` can also be listed on their own, e.g. `scopes=posting,comments_read`. - A read area asks the platform for the same scopes as its write area where the platform cannot separate read from write (Meta comments and inbox, X, TikTok, Reddit, YouTube). Zernio refuses the writes itself. - Platforms whose dialog cannot be reduced (e.g. discord) show the full consent and store the account read-only. - Analytics, comments and the inbox read as usual. - Publishing (`POST /v1/posts`, `PUT /v1/posts/{postId}`, retry), comment writes (reply, edit, delete, hide, like, pin, private reply) and messages (send, start a conversation) answer 403 `account_read_only` (`permission_error`). - `details.requiredScope` names the missing area: `posting`, `comments` or `messaging`. With `posting,comments_read`, only comment writes get this 403. - Posts already scheduled on the account fail with \"This account was connected read-only. Reconnect it with Posting to publish, then reschedule the post.\" - To give it write access, reconnect it (`reconnectAccountId`) without `scopes` for full access, or with the area it needs. - Rejected with 400 `INVALID_FIELD_VALUE` on google and microsoft: pass their mailbox areas instead. - Accounts connected without `scopes`, or with a list that has no read area (e.g. `scopes=analytics`), keep every write.  What each area asks for, per platform (Google scopes shortened to their last path segment):  | Platform | `posting` | `analytics` | `comments` | `messaging` | `ads` | Always requested | |---|---|---|---|---|---|---| | facebook | `pages_manage_posts`, `pages_manage_metadata` | `read_insights`, `pages_read_user_content` | `pages_manage_engagement`, `pages_read_user_content`, `pages_manage_metadata` | `pages_messaging`, `pages_manage_metadata` | `ads_management`, `ads_read`, `leads_retrieval`, `pages_manage_ads`, `instagram_basic`, `business_management`, `pages_manage_metadata` | `pages_show_list`, `pages_read_engagement` | | instagram (Instagram Login) | `instagram_business_content_publish` | `instagram_business_manage_insights` | `instagram_business_manage_comments` | `instagram_business_manage_messages` | none | `instagram_business_basic` | | instagram (`loginMethod=facebook_login`) | `instagram_content_publish` | `instagram_manage_insights` | `instagram_manage_comments` | `instagram_manage_messages` | `ads_management`, `ads_read`, `leads_retrieval`, `pages_manage_ads` | `instagram_basic`, `pages_show_list`, `pages_read_engagement`, `business_management`, `pages_messaging`, `pages_manage_metadata` | | linkedin | `w_member_social`, `w_organization_social`, `r_organization_social`, `r_organization_followers` | `r_member_postAnalytics`, `r_member_profileAnalytics`, `rw_organization_admin`, `r_organization_social`, `r_organization_followers` | `w_member_social`, `w_member_social_feed`, `w_organization_social`, `w_organization_social_feed`, `r_organization_social`, `r_organization_social_feed` | none | `r_ads`, `rw_ads`, `r_ads_reporting`, `r_marketing_leadgen_automation`, `rw_conversions` | `openid`, `profile`, `email`, `r_basicprofile`, `rw_organization_admin` | | twitter | `tweet.write`, `media` | (in the always-requested set) | `tweet.write`, `like.write`, `tweet.moderate.write` | `dm.read`, `dm.write`, `media` | none | `tweet.read`, `users.read`, `offline.access` | | tiktok | `video.publish`, `video.upload` | `user.info.stats`, `user.insights`, `video.list`, `video.insights` | `comment.list`, `comment.list.manage`, `video.list` | `message.list.read`, `message.list.send`, `message.list.manage` | none | `user.info.basic`, `user.info.username`, `user.info.profile`, `user.account.type`, `video.list` | | youtube | `youtube.upload` | `yt-analytics.readonly` | `youtube.force-ssl` | none | none | `youtube` | | threads | `threads_content_publish`, `threads_manage_replies`, `threads_delete` | `threads_manage_insights` | `threads_content_publish`, `threads_read_replies`, `threads_manage_replies`, `threads_delete` | none | none | `threads_basic` | | reddit | `submit`, `read`, `mysubreddits`, `flair`, `history`, `edit` | `read`, `history` | `read`, `history`, `edit`, `vote` | `privatemessages` | none | `identity` | | pinterest | `boards:write`, `pins:read`, `pins:write` | `pins:read`, `user_accounts:read` | none | none | `ads:read`, `ads:write`, `boards:write`, `pins:read`, `pins:write` | `boards:read`, `user_accounts:read` | | googlebusiness | `business.manage` | `business.manage` | `business.manage` | none | none | `business.manage`, `userinfo.profile`, `userinfo.email` | | slack | `chat:write`, `chat:write.public`, `chat:write.customize`, `files:write`, `files:read` | none | none | `chat:write`, `chat:write.customize`, `files:write`, `files:read`, `channels:history`, `groups:history`, `im:history`, `mpim:history`, `im:read`, `im:write`, `mpim:read`, `users:read`, `reactions:read`, `reactions:write` | none | `channels:join`, `channels:read`, `groups:read`, `team:read` |  Google and Microsoft accounts use the mailbox areas instead (`scopes` is required there):  | Platform | `email` | `calendar` | `files` | `contacts` | Always requested | |---|---|---|---|---|---| | google | `gmail.modify` | `calendar` | `drive.file` (only files Zernio created or the user picked, see the Files tag) | `contacts.readonly` | `openid`, `userinfo.email`, `userinfo.profile` | | microsoft | `Mail.ReadWrite`, `Mail.Send` | `Calendars.ReadWrite` | `Files.ReadWrite` | `Contacts.Read` | `openid`, `profile`, `email`, `offline_access`, `User.Read` |  Areas accumulate: reconnecting with more areas widens the grant, and `GET /v1/accounts/{accountId}/health` reports the result.  On amazonads, `scopes` takes `ads` or `ads_read`: the consent is unchanged and `ads_read` makes the connection read-only in Zernio. Left out, a reconnect keeps the connection's access.  `ads_read` (facebook, linkedin, pinterest) connects ads read-only:  - It asks for the ads read scopes and the platform's always-requested scopes (table above): facebook `ads_read`, `pages_show_list` and `pages_read_engagement`; linkedin `r_ads` and `r_ads_reporting`; pinterest `ads:read` and `pins:read`. Nothing that can change ads or audiences, or read leads, is requested. LinkedIn also leaves out `rw_organization_admin`, so no Company Page picker opens. - Ad reads and insights work. Every ad write through a connection made with `ads_read` and without `ads` answers 403 `ads_connection_read_only`. - Reconnect with `ads` to give it write access. - To connect a Meta ad account read-only, use `GET /v1/connect/facebook/ads?scopes=ads_read`.  On tiktok, a connect without `posting` returns 409 `INVALID_RESOURCE_STATE` (`param: scopes`) when the profile already holds an account from Zernio's older TikTok app: that account can only be replaced by a grant that includes posting.  |  |
**login_hint** | Option<**String**> | google and microsoft only: pre-fills the account picker with this address so the user lands on the right mailbox. |  |
**headless** | Option<**bool**> | When true, the user is redirected to your redirect_url with raw OAuth data (code, state) instead of Zernio's default account selection UI. Use this to build a custom connect experience. |  |[default to false]
**login_method** | Option<**String**> | Instagram only: which of the two Instagram connection methods to use. Ignored for every other platform.  - `instagram_login` (default when omitted): the Instagram Login dialog. The user authorizes their Instagram professional account directly, no Facebook Page required. Exception: if omitted and `reconnectAccountId` names an account connected with `facebook_login`, the reconnect keeps that method. - `facebook_login`: the Facebook Login dialog (\"Instagram API with Facebook Login\"). The user authorizes a Facebook Page with a linked Instagram professional account, and every API call for that account runs through the Page. Use it when the customer manages Instagram through a Page and expects the Facebook consent screen.  With `facebook_login` the user picks a Page, so the callback continues at the account-selection step, `/v1/connect/instagram/select-account`. The default `instagram_login` has no selection step and connects directly.  `facebook_login` supports `headless=true` like the other selection platforms. The callback redirects to your `redirect_url` with `profileId`, `tempToken`, `platform=instagram`, `step=select_account`, `userProfile` and `connect_token`.  `userProfile` is the Facebook user's profile, same shape and encoding as the Facebook `step=select_page` redirect. Pass `profileId`, `tempToken` and `connect_token` into the select-account endpoints to finish.  |  |[default to instagram_login]
**onboarding** | Option<**String**> | WhatsApp only. Ignored for every other platform. Controls which screen Meta's Embedded Signup popup shows.  If omitted, the connection defaults to coexistence (same as `business_app` below), preserving existing behavior for numbers already on the WhatsApp Business app.  `api`: standard Embedded Signup, showing Meta's WABA/number picker. Use this to connect a phone number already on Cloud API elsewhere.  `business_app`: coexistence, i.e. 'Connect existing WhatsApp Business app' (a number shared between Cloud API and the consumer WhatsApp Business app).  |  |
**signup** | Option<**String**> | WhatsApp only. Rejected with 400 `INVALID_FIELD_VALUE` on any other platform.  `hosted`: `authUrl` points at a Zernio-hosted page on zernio.com instead of Meta's OAuth dialog, and the response carries `authUrl` only (no `state`). That page opens Meta's Embedded Signup popup itself, so it connects exactly the WhatsApp Business Account and number the user picked in the popup.  **When to use it**: your users' Facebook logins manage several WhatsApp accounts. On the default redirect flow Meta only returns an authorization code, so when that login can see more than one number the user lands on Zernio's number picker and has to choose again.  **Flow**: nothing to embed and no domain setup. Send the user to `authUrl`; they come back to `redirect_url` with the same params as the redirect flow.  - Success: `connected=whatsapp`, `profileId`, `accountId`, `username` (plus `connect_token` for API-key callers). - Failure: `error` and `platform=whatsapp`, with the same values and extras as the redirect flow (see below), plus two of its own.  Redirect-flow failures: `one_whatsapp_per_profile`, `whatsapp_number_already_connected`, `whatsapp_number_pinned_to_profile` and `whatsapp_coexistence_not_registered` with `is_user_fixable=true`; `payment_required` with `reason` and `dashboard_url`; `whatsapp_error` with `error_message` when Meta reported one.  Hosted-only failures:  - `connection_cancelled`: the popup was closed before finishing (`error_message` carries Meta's last reported step or error when there is one). - `session_expired`: the user took longer than the 60 minute window the hosted page is valid for. Restart the flow with a new call.  **Same as the redirect flow**: `onboarding` is carried through, and a pre-verified Zernio-provisioned number is attached.  When a previously disconnected account for this profile can simply be re-enabled, this endpoint re-enables it and returns the account directly instead of a URL. `headless` has no effect, because there is no selection step left to hand you.  **The page** shows the same guidance as the Zernio dashboard: a pre-verified Zernio-provisioned number is called out by name (\"choose it in Meta's list, no code will be asked\").  Coexistence and standard signups get their explainer video, and a step-by-step checklist stays visible while Meta's popup is open. Skin it with `brandName`, `primaryColor` and `language` below.  |  |
**brand_name** | Option<**String**> | Your product name, for the two branded pages. Trimmed; 1 to 60 characters.  - With `signup=hosted` (WhatsApp): replaces Zernio in the page title (\"Connect your WhatsApp number to <brandName>\"). - With `welcome=true`: fills the heading (\"<brandName> wants to connect to your <platform>\"). Without it the screen shows Zernio and the Zernio mark.  Both pages keep a Zernio mark: they are co-branded, not white-label. Rejected with 400 `INVALID_FIELD_VALUE` without `signup=hosted` or `welcome=true`. Sealed into the page link at issue time, so editing the URL cannot change it.  |  |
**primary_color** | Option<**String**> | Hex colour (`#RRGGBB`) for the primary button on the hosted WhatsApp signup page (`signup=hosted`) or the welcome screen (`welcome=true`). Validated server-side; anything else is a 400 `INVALID_FIELD_VALUE`. Rejected without one of the two. |  |
**welcome** | Option<**bool**> | Any platform. When `true`, `authUrl` points to a Zernio-hosted welcome screen showing your brand next to the platform (\"<brandName> wants to connect to your <platform>\"). Its button reads Connecting for about a second, then sends the user to the platform's authorization screen with no click.  The rest of the flow is unchanged.  - `brandName`, `logoUrl`, `primaryColor` and `welcomeTheme` are optional and default to Zernio's own name, mark and look. - The link is valid for 30 minutes; after that the page asks the user to start again. - The brand also carries to the account and channel pickers Zernio shows after authorization. - With no `redirect_url`, the flow ends on a branded Zernio-hosted page saying whether the account connected, instead of the Zernio dashboard. - Cannot be combined with `headless=true` or `signup=hosted` (400 `INVALID_FIELD_VALUE`). - The platform's authorization screen still names the Zernio app.  Recommended. When left out, the screen is shown if the workspace saved it as on by default (`PUT /v1/connect/welcome-screen`), except with `headless=true` or `signup=hosted`. Pass `false` to skip it.  Branding you leave out of the call comes from those saved settings, and a `welcomeTheme` you send is merged key by key over the saved theme.  |  |
**welcome_theme** | Option<**String**> | Welcome screen only (`welcome=true`). A URL-encoded JSON object that restyles and rewords the screen. All keys are optional.  - **Copy**: `heading` (up to 120 characters); `trustLine`, `consentLine` and `statusLine` (up to 200 each, `statusLine` being the line above the button); `buttonLabel` (up to 30, the label of the link the button becomes if the redirect stalls). - **Closing page** (shown when there is no `redirect_url`): `successHeading` and `errorHeading` (up to 120), `successBody` and `errorBody` (up to 200). All copy may contain the placeholders `{brand}` and `{platform}`. - **Colors**: `primaryColor` (the button), `accentColor` (the header gradient, built as a scale of that colour, and the icons), `pageColor`, `cardColor` and `textColor`, all as `#RRGGBB`. - **Style**: `cornerRadius` as an integer from 0 to 24 (pixels); `font` as `sans`, `serif` or `mono`; `bannerStyle` as `waves` (default, halftone waves in `accentColor`), `solid` (a flat tint of `accentColor`) or `plain` (no banner fill); `halftone`, the former default, is still accepted and shows as `waves`. - **Icons**: `trustLineIcon` (default `shield`) and `consentLineIcon` (default `user`), each one of `shield`, `lock`, `link`, `check`, `user`, `sparkles` or `none`. - **Visibility**: `hide`, an array of any of `heading`, `trustLine`, `consentLine`, `statusLine`, `successBody` and `errorBody`, removes those lines from the screens. - **Links**: `termsUrl` and `privacyUrl` (https, up to 2048 characters) add small Terms and Privacy links at the bottom of every hosted screen.  A `primaryColor` here wins over the `primaryColor` parameter. Unknown keys, invalid JSON or an invalid value are a 400 `INVALID_FIELD_VALUE`. Rejected when the welcome screen is not shown.  Example: `{\"heading\":\"Link your {platform} to {brand}\",\"cardColor\":\"#FFF7ED\",\"cornerRadius\":12}`.  |  |
**logo_url** | Option<**String**> | Welcome screen only (`welcome=true`): https URL of your logo, shown in a square tile, so use a square image. Without it the tile shows the first letter of `brandName`, or the Zernio mark when there is no `brandName` either. Rejected with 400 `INVALID_FIELD_VALUE` when the welcome screen is not shown. |  |
**language** | Option<**String**> | Hosted signup page only (`signup=hosted`, WhatsApp): language of the page and its follow-along guide. Explainer videos stay in English. Default `en`. Rejected without `signup=hosted`. |  |
**handoff** | Option<**bool**> | Let the user finish on their phone. When `true`, the response also carries `handoff`. Show `handoff.url` as a QR code in your app (any QR library); the user scans it and the welcome screen opens on the phone, already carrying this connect.  They log in to the platform there without signing in to anything else. The phone ends on a Zernio result screen telling them to go back to their computer.  - Learn the outcome by polling `GET /v1/connect/handoffs/{handoffId}` (every 2 to 5 seconds is fine) or from the `account.connected` webhook. - Shows the welcome screen with your branding parameters or saved settings. - Cannot be combined with `welcome=false`, `headless=true`, `signup`, `redirect=true` or `redirect_url` (400 `INVALID_FIELD_VALUE`). - `handoff.url` works for 30 minutes. - When the account is re-enabled straight away, the response carries `account` instead, as without `handoff`.  |  |[default to false]

### Return type

[**models::GetConnectUrl200Response**](getConnectUrl_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_connect_welcome_screen

> models::ConnectWelcomeScreen get_connect_welcome_screen()
Get the saved welcome screen

The workspace's saved welcome screen settings, shared by the whole team. With `showByDefault` on, every `GET /v1/connect/{platform}` made with your API key shows the welcome screen before the platform's authorization screen, without `welcome=true` or any branding parameter. Connects started from the Zernio dashboard always show it, with this branding when saved.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ConnectWelcomeScreen**](ConnectWelcomeScreen.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_email_connect_url

> models::GetEmailConnectUrl200Response get_email_connect_url(profile_id, redirect_url, email, name, reconnect_account_id)
Get a hosted link to connect any mailbox

One link for any address. The page asks for the email first, sends Gmail, Google Workspace, Outlook.com and Microsoft 365 (found by domain or MX) to their OAuth connect, and every other mailbox to IMAP with the provider's app-password steps. Valid for one hour.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** |  | [required] |
**redirect_url** | Option<**String**> | Where the page sends the user afterwards, with status, accountId, platform and email (or status=error and error). |  |
**email** | Option<**String**> | Prefills the address and skips the first screen. |  |
**name** | Option<**String**> | Display name for sent mail; the page asks for it when absent. |  |
**reconnect_account_id** | Option<**String**> | An IMAP, Google or Microsoft account on this profile to reconnect; its accountId stays the same. IMAP asks only for the new password. Google and Microsoft open that provider's sign-in with the address as the hint and the held areas asked again. Other platforms answer 400, unknown ids 404. |  |

### Return type

[**models::GetEmailConnectUrl200Response**](getEmailConnectUrl_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_facebook_pages

> models::GetFacebookPages200Response get_facebook_pages(account_id, refresh)
List Facebook pages

Returns all Facebook Pages the connected account has access to, including the currently selected Page and the Instagram professional account linked to each Page.  Works on `facebook` accounts and on `metaads` accounts (classic and Facebook Login for Business connections).  - Business-login `metaads` connection: `selectedPageId` is the default Page ads run as, and every listed Page can be passed as `pageId` on POST /v1/ads/create. - Classic `metaads` connection: there is no default Page, so `selectedPageId` is null. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**refresh** | Option<**bool**> | When true, bypasses the page cache and fetches fresh pages from Meta. Rate-limited server-side to 1 refresh per 60s. Pages no longer accessible to the connected account will be removed from the list on refresh.  |  |

### Return type

[**models::GetFacebookPages200Response**](getFacebookPages_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_gmb_locations

> models::GetGmbLocations200Response get_gmb_locations(account_id, search, filter, limit)
List Google Business Profile locations

Returns Google Business Profile locations the connected account can access, plus the currently selected location.  The list is bounded (see hasMore). For accounts that own many locations:  - use the search or filter query params to find a specific one instead of loading them all; - or raise limit to enumerate an account with more than 100 locations. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**search** | Option<**String**> | Free-text search on the business name, applied server-side by Google. Use for accounts with many locations. |  |
**filter** | Option<**String**> | Raw Google Business Information API filter expression (advanced; takes precedence over search), e.g. storeCode=\"LH279411\". |  |
**limit** | Option<**i32**> | Max locations to return (default 100, max 500). Raise it to enumerate an account with more than 100 locations; for accounts with thousands, use search/filter instead. |  |[default to 100]

### Return type

[**models::GetGmbLocations200Response**](getGmbLocations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_gohighlevel_connect_url

> models::GetGohighlevelConnectUrl200Response get_gohighlevel_connect_url(profile_id, redirect_url, reconnect_account_id)
Get LeadConnector OAuth connect URL

Initiates OAuth (authorization code, no PKCE) for the Zernio LeadConnector Marketplace app. Each LeadConnector sub-account (location) becomes one connected account with `platform: gohighlevel`. An agency that installs the app across its sub-accounts gets one connected account per installed sub-account.  ### Flow  1. Redirect the user to `authUrl` (LeadConnector's install screen). 2. After the install, LeadConnector returns the browser to Zernio's callback. 3. Zernio redirects to `redirect_url` (or the dashboard when omitted).  On success the redirect carries `connected=gohighlevel`, `profileId` and `accountId`. On failure it carries `error` (`gohighlevel_access_denied`, `gohighlevel_invalid_state` or `gohighlevel_connection_failed`), `platform=gohighlevel` and `error_message`.  Reconnecting the same sub-account on the same profile updates the stored connection in place and keeps its settings. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The LeadConnector location connection being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same location. |  |

### Return type

[**models::GetGohighlevelConnectUrl200Response**](getGohighlevelConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_google_analytics_connect_url

> models::GetGoogleAnalyticsConnectUrl200Response get_google_analytics_connect_url(profile_id, redirect_url, reconnect_account_id, welcome, brand_name, logo_url, primary_color, welcome_theme)
Get Google Analytics OAuth connect URL

Starts OAuth for Google Analytics (GA4). Each connected GA4 property becomes its own account with platform `googleanalytics`; it reads reports and does not post.  Requested scope: `https://www.googleapis.com/auth/analytics.readonly`.  ### Flow  Redirect the user to `authUrl`.  - **One readable property:** Zernio connects it and redirects to `redirect_url` (or the dashboard) with `connected=googleanalytics`, `profileId`, `accountId` and `username` (the property name). - **Several properties:** the user first picks one on a Zernio-hosted page, which then redirects the same way.  ### Your own property picker  Add `headless=true` to `redirect_url`. Zernio then redirects there with `step=select_property`, `profileId`, `platform=googleanalytics` and a `pendingDataToken` for `GET /v1/connect/googleanalytics/properties` and `POST /v1/connect/googleanalytics/select-property`.  ### Errors  On failure the redirect carries `error`, `platform=googleanalytics` and `error_message`. Errors include:  - `googleanalytics_scope_missing`: the user unticked Analytics access. - `googleanalytics_no_properties` 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | Zernio account ID of the Google Analytics account being reconnected. Picking a different property then fails instead of adding a second account. |  |
**welcome** | Option<**bool**> | When `true`, `authUrl` opens on the Zernio-hosted welcome screen with your brand, as on GET /v1/connect/{platform}, naming Google Analytics.  - With no `redirect_url`, the flow ends on the branded result page instead of the Zernio dashboard. - When left out, the screen shows if the workspace saved it as on by default (`PUT /v1/connect/welcome-screen`). Pass `false` to skip it. - Cannot be combined with `headless=true` in `redirect_url` (400 `INVALID_FIELD_VALUE`).  |  |
**brand_name** | Option<**String**> | Welcome screen only: your product name in its heading. Same rules as on GET /v1/connect/{platform}. |  |
**logo_url** | Option<**String**> | Welcome screen only: https URL of your square logo. Rejected with 400 `INVALID_FIELD_VALUE` when the welcome screen is not shown. |  |
**primary_color** | Option<**String**> | Welcome screen only: hex colour (`#RRGGBB`) of its button. |  |
**welcome_theme** | Option<**String**> | Welcome screen only: a URL-encoded JSON object restyling and rewording the welcome screen and the result page, with the keys documented on GET /v1/connect/{platform}. Rejected when the welcome screen is not shown. |  |

### Return type

[**models::GetGoogleAnalyticsConnectUrl200Response**](getGoogleAnalyticsConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_google_search_console_connect_url

> models::GetGoogleAnalyticsConnectUrl200Response get_google_search_console_connect_url(profile_id, redirect_url, reconnect_account_id, welcome, brand_name, logo_url, primary_color, welcome_theme)
Get Google Search Console OAuth connect URL

Starts OAuth for Google Search Console. Each connected site becomes its own account with platform `googlesearchconsole`; it reads Google Search data and does not post.  Requested scope: `https://www.googleapis.com/auth/webmasters.readonly`.  ### Flow  Redirect the user to `authUrl`.  - **One verified site:** Zernio connects it and redirects to `redirect_url` (or the dashboard) with `connected=googlesearchconsole`, `profileId`, `accountId` and `username` (the site, such as `acme.com`). - **Several sites:** the user first picks one on a Zernio-hosted page, which then redirects the same way.  ### Your own site picker  Add `headless=true` to `redirect_url`. Zernio then redirects there with `step=select_site`, `profileId`, `platform=googlesearchconsole` and a `pendingDataToken` for `GET /v1/connect/googlesearchconsole/sites` and `POST /v1/connect/googlesearchconsole/select-site`.  ### Errors  On failure the redirect carries `error`, `platform=googlesearchconsole` and `error_message`. Errors include:  - `googlesearchconsole_scope_missing`: the user unticked Search Console access. - `googlesearchconsole_no_sites`: the Google account has no verified Search Console site. - `googlesearchconsole_no_refresh_token`: Google returned no refresh token; connect again. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | Zernio account ID of the Google Search Console account being reconnected. Picking a different site then fails instead of adding a second account. |  |
**welcome** | Option<**bool**> | When `true`, `authUrl` opens on the Zernio-hosted welcome screen with your brand, as on GET /v1/connect/{platform}, naming Google Search Console.  - With no `redirect_url`, the flow ends on the branded result page instead of the Zernio dashboard. - When left out, the screen shows if the workspace saved it as on by default (`PUT /v1/connect/welcome-screen`). Pass `false` to skip it. - Cannot be combined with `headless=true` in `redirect_url` (400 `INVALID_FIELD_VALUE`).  |  |
**brand_name** | Option<**String**> | Welcome screen only: your product name in its heading. Same rules as on GET /v1/connect/{platform}. |  |
**logo_url** | Option<**String**> | Welcome screen only: https URL of your square logo. Rejected with 400 `INVALID_FIELD_VALUE` when the welcome screen is not shown. |  |
**primary_color** | Option<**String**> | Welcome screen only: hex colour (`#RRGGBB`) of its button. |  |
**welcome_theme** | Option<**String**> | Welcome screen only: a URL-encoded JSON object restyling and rewording the welcome screen and the result page, with the keys documented on GET /v1/connect/{platform}. Rejected when the welcome screen is not shown. |  |

### Return type

[**models::GetGoogleAnalyticsConnectUrl200Response**](getGoogleAnalyticsConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_hub_spot_connect_url

> models::GetHubSpotConnectUrl200Response get_hub_spot_connect_url(profile_id, redirect_url, reconnect_account_id)
Get HubSpot OAuth connect URL

Initiates OAuth for a HubSpot portal. HubSpot is a connect-only CRM platform: the connected account does not post, read analytics or run ads.  One HubSpot portal can be connected per profile. Connecting a different portal to a profile that already has one redirects with `error=hubspot_profile_has_portal`.  ### Flow  1. Redirect the user to `authUrl`. 2. After authorization, HubSpot returns the browser to Zernio's internal callback. 3. Zernio redirects to `redirect_url` (or the dashboard when omitted).  On success the redirect carries `connected=hubspot`, `profileId`, `accountId` and `username` (the portal domain). On failure it carries `error`, `platform=hubspot` and `error_message`.  Reconnecting the same portal and profile updates the stored connection in place and keeps its settings.  Requested scopes: `oauth`, `crm.objects.contacts.read`, `crm.objects.contacts.write`. Optional: `crm.objects.deals.read` (deals in ad results), `automation` (the Send WhatsApp template workflow action), `crm.objects.deals.write` and `crm.objects.owners.read` (the CRM API). A portal connected before an optional scope existed reconnects to grant it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The HubSpot portal connection being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same portal. |  |

### Return type

[**models::GetHubSpotConnectUrl200Response**](getHubSpotConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_linked_in_organizations

> models::GetLinkedInOrganizations200Response get_linked_in_organizations(account_id)
List LinkedIn orgs

Returns LinkedIn organizations (company pages) the connected account has admin access to.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |

### Return type

[**models::GetLinkedInOrganizations200Response**](getLinkedInOrganizations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_o_auth_app

> models::CreateOAuthApp201Response get_o_auth_app(app_id)
Get an OAuth app

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |

### Return type

[**models::CreateOAuthApp201Response**](createOAuthApp_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_org_connection

> models::CreateGoogleOrgConnection201Response get_org_connection(org_connection_id)
Get an organization connection

One organization connection with its status and setup instructions.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_connection_id** | **String** |  | [required] |

### Return type

[**models::CreateGoogleOrgConnection201Response**](createGoogleOrgConnection_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_page_webhook_subscription

> models::GetPageWebhookSubscription200Response get_page_webhook_subscription(account_id)
Read an account's webhook subscription

Returns the webhook fields Zernio's app is subscribed to on the connected Page, read live from Meta. Use it to confirm `leadgen` is present: a Page missing it keeps delivering every other event while lead ads stop arriving, with nothing to indicate it.  For an Instagram account connected through Instagram Login it returns the subscription record (`subscriptionId`) and the webhook fields Meta did not subscribe (`missingFields`). An Instagram account connected through Facebook Login returns 409: its webhooks ride the Facebook Page subscription. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |

### Return type

[**models::GetPageWebhookSubscription200Response**](getPageWebhookSubscription_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_pending_o_auth_data

> models::GetPendingOAuthData200Response get_pending_o_auth_data(token)
Get pending OAuth data

Fetch pending OAuth data for headless mode using the pendingDataToken from the redirect URL. No authentication required.  ### Scope  This endpoint is used where the selection list is too large to fit in URL params:  - LinkedIn organizations - Google Business Profile locations - Slack channels - Snapchat profiles - Pinterest boards  The redirect carries a `pendingDataToken` instead of the full payload. The response includes the corresponding selection array (e.g. `boards` for Pinterest).  For LinkedIn, add `pendingDataOnly=true` to your `redirect_url` to keep `tempToken`, `userProfile` and `organizations` out of the redirect: it then carries only `pendingDataToken`, and this endpoint returns `tempToken`, `refreshToken`, `userProfile` and `organizations` for POST /v1/connect/linkedin/select-organization. Other platforms ignore it.  WhatsApp, Facebook and other platforms pass selection state directly via URL query params on the redirect (`profileId`, `tempToken`, `step`), and no pending record is created. So this endpoint will return 404 for those flows. Use the platform-specific selection endpoint instead (e.g. `/v1/connect/whatsapp/select-phone-number`).  ### Token lifetime  Reading the token does not consume it, so this fetch is repeatable until the token expires 1 hour after issuance.  Completing the platform selection deletes the pending record, so the token stops working from then on. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**token** | **String** | The pending data token from the OAuth redirect URL (pendingDataToken parameter) | [required] |

### Return type

[**models::GetPendingOAuthData200Response**](getPendingOAuthData_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_pinterest_boards

> models::GetPinterestBoards200Response get_pinterest_boards(account_id)
List Pinterest boards

Returns the boards available for a connected Pinterest account. Use this to get a board ID when creating a Pinterest post.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |

### Return type

[**models::GetPinterestBoards200Response**](getPinterestBoards_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_reddit_flairs

> models::GetRedditFlairs200Response get_reddit_flairs(account_id, subreddit)
List subreddit flairs

Temporarily unavailable: Reddit has blocked third-party apps from its API, so this endpoint returns 503 `PLATFORM_DISABLED` until Reddit restores access. Reddit Ads is not affected.  Returns available post flairs for a subreddit. Some subreddits require a flair when posting. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**subreddit** | **String** | Subreddit name (without \"r/\" prefix) to fetch flairs for | [required] |

### Return type

[**models::GetRedditFlairs200Response**](getRedditFlairs_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_reddit_subreddits

> models::GetRedditSubreddits200Response get_reddit_subreddits(account_id)
List Reddit subreddits

Temporarily unavailable: Reddit has blocked third-party apps from its API, so this endpoint returns 503 `PLATFORM_DISABLED` until Reddit restores access. Reddit Ads is not affected.  Returns the subreddits the connected Reddit account can post to. Use this to get a subreddit name when creating a Reddit post. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |

### Return type

[**models::GetRedditSubreddits200Response**](getRedditSubreddits_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_salesforce_connect_url

> models::GetSalesforceConnectUrl200Response get_salesforce_connect_url(profile_id, environment, redirect_url, reconnect_account_id)
Get Salesforce OAuth connect URL

Initiates OAuth (authorization code with PKCE) for a Salesforce org. Salesforce is a connect-only CRM platform: inbox contacts are matched to Contacts and Leads, and each day of conversation is logged as a Task.  The org must have the Zernio Salesforce package installed first: it carries the app Salesforce authorizes. Production orgs install it from `https://login.salesforce.com/packaging/installPackage.apexp?p0=04tfj000000llzZAAQ`, sandboxes from the same path on `test.salesforce.com`. Without it the redirect carries `error=salesforce_package_not_installed`.  One Salesforce org can be connected per profile. Connecting a different org to a profile that already has one redirects with `error=salesforce_profile_has_org`.  ### Flow  1. Redirect the user to `authUrl`. 2. After authorization, Salesforce returns the browser to Zernio's internal callback. 3. Zernio redirects to `redirect_url` (or the dashboard when omitted).  On success the redirect carries `connected=salesforce`, `profileId`, `accountId` and `username`. On failure it carries `error`, `platform=salesforce` and `error_message`.  Reconnecting the same org and profile updates the stored connection in place and keeps its settings.  Requested scopes: `api`, `refresh_token`, `id`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**environment** | Option<**String**> | Sign in at login.salesforce.com (`production`, also Developer Edition orgs) or test.salesforce.com (`sandbox`). |  |[default to production]
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The Salesforce org connection being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same org. |  |

### Return type

[**models::GetSalesforceConnectUrl200Response**](getSalesforceConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_shopify_connect_url

> models::GetShopifyConnectUrl200Response get_shopify_connect_url(profile_id, shop, redirect_url)
Get Shopify OAuth connect URL

Initiate the Shopify OAuth flow for a store. Returns an `authUrl` to redirect the merchant to.  Shopify is a connect-only platform: the connected account does not publish social posts. It powers the Blogs API (`/v1/accounts/{accountId}/blogs`) and the Products API (`/v1/accounts/{accountId}/products`).  ### Flow  1. Redirect the merchant to `authUrl`. 2. After they approve the install, Shopify redirects their browser to Zernio's callback, and the account is created on the profile (platform `shopify`). 3. The browser is redirected to `redirect_url` with `connected`, `profileId`, `accountId` and `username` (the store's myshopify.com domain) added, or to the Zernio dashboard when omitted.  The account is the store the merchant approved, which can differ from `shop`, so bind on `accountId`.  ### Scopes  Every install requests `read_content`, `write_content`, `read_products`, `write_products`, `write_pixels` and `read_customer_events`. The last two are only used by tracking pixels: connecting a store installs none, and an installed pixel receives storefront and checkout events. Reading customers and orders through the API needs separate optional scopes that the merchant approves later.  Connecting the same profile to a store again refreshes the stored token in place. This is how a store connected under an older grant picks up the product scopes (added 16 September 2026) or the pixel scopes (added 28 September 2026). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**shop** | **String** | The myshopify.com store domain to connect, e.g. `your-store.myshopify.com` (the bare `your-store` prefix is accepted too). | [required] |
**redirect_url** | Option<**String**> | Your custom redirect URL after connection completes. MUST be an absolute http(s) URL or a custom app scheme for mobile deeplinks (e.g. myapp://callback); a relative path is rejected with 400 INVALID_REDIRECT_URL. On failure an `error` query param is appended. |  |

### Return type

[**models::GetShopifyConnectUrl200Response**](getShopifyConnectUrl_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_stripe_connect_url

> models::GetStripeConnectUrl200Response get_stripe_connect_url(profile_id, redirect_url, reconnect_account_id)
Get Stripe connect URL

Initiates Stripe Connect OAuth for the customer's own Stripe account. Zernio only reads its payments. Stripe is a connect-only sales source: each paid charge becomes a `Purchase` event in `GET /v1/events` (source `stripe`), and refunds lower or retract it.  One Stripe account can be connected per profile. Connecting a different account to a profile that already has one redirects with `error=stripe_profile_has_account`.  ### Flow  1. Redirect the user to `authUrl`. 2. After authorization, Stripe returns the browser to Zernio's internal callback. 3. Zernio redirects to `redirect_url` (or the dashboard when omitted).  On success the redirect carries `connected=stripe`, `profileId`, `accountId` and `username` (the Stripe account name). On failure it carries `error`, `platform=stripe` and `error_message`.  To match a payment to the ad campaign behind it, set `zrn`, `gclid`, `fbclid` or `utm_*` keys (and optionally `landing_url`) in the metadata of the Checkout Session, PaymentIntent or subscription. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The Stripe connection being reconnected. The callback refuses to write to any other account. |  |

### Return type

[**models::GetStripeConnectUrl200Response**](getStripeConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_subreddit_rules

> models::GetSubredditRules200Response get_subreddit_rules(account_id, subreddit)
Get subreddit rules

Temporarily unavailable: Reddit has blocked third-party apps from its API, so this endpoint returns 503 `PLATFORM_DISABLED` until Reddit restores access. Reddit Ads is not affected.  Returns a subreddit's posting rules plus Reddit's site-wide rules, so you can check them before submitting and avoid a removal.  Use this alongside `GET /v1/tools/validate/subreddit`, which only confirms that a subreddit exists and reports its basic posting settings. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of the Reddit account | [required] |
**subreddit** | **String** | Subreddit name (without the \"r/\" prefix) | [required] |

### Return type

[**models::GetSubredditRules200Response**](getSubredditRules_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_telegram_connect_status

> models::GetTelegramConnectStatus200Response get_telegram_connect_status(profile_id, purpose)
Generate Telegram code

Generate an access code (valid 15 minutes) for connecting a Telegram channel or group. Add the bot as admin, then send the code + @yourchannel to the bot. Poll PATCH /v1/connect/telegram to check status.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | The profile ID to connect the Telegram account to | [required] |
**purpose** | Option<**String**> | Connect the account for notifications only. Slack and Telegram only: `GET /v1/connect/{platform}` returns 400 for any other platform, and other platforms' own connect endpoints ignore it.  The account is free, receives Zernio notifications, and cannot publish. To publish with it, connect it again without `purpose`. If the chat is already connected for publishing, the bot refuses the code in the private chat and the code stays pending.  |  |

### Return type

[**models::GetTelegramConnectStatus200Response**](getTelegramConnectStatus_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_webflow_connect_url

> models::GetWebflowConnectUrl200Response get_webflow_connect_url(profile_id, redirect_url, reconnect_account_id)
Get Webflow OAuth URL

Returns Webflow's consent URL for the Zernio Webflow app.  ### Flow  1. The user picks exactly one site on Webflow's consent screen. 2. Webflow returns the browser to Zernio's internal callback, which connects that site. 3. Zernio redirects to `redirect_url` (or the dashboard when omitted).  Picking several sites connects none and redirects with `error=webflow_pick_one_site`.  ### Notes  - Connecting a site already connected with a site token upgrades the same account. - Only an OAuth connection can install tracking tags on the site (`installTrackingTagOnStore`); blogs work with either. - The token does not expire. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The Webflow site connection being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same site. |  |

### Return type

[**models::GetWebflowConnectUrl200Response**](getWebflowConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_wechat_connect_url

> models::GetWechatConnectUrl200Response get_wechat_connect_url(profile_id, redirect_url, reconnect_account_id)
Get WeChat QR authorization URL

Connects a WeChat Official Account by QR code authorization through Zernio's WeChat Open Platform third-party platform. The account admin scans a QR code with WeChat and confirms; no AppSecret, IP whitelist or server configuration is needed, and messages reach Zernio as soon as the account is connected.  ### Flow  1. Redirect the user to `authUrl`. It is a Zernio page that sends the browser on to WeChat's authorization page (a QR code on desktop, a confirmation screen inside WeChat). Open it as a top-level navigation, not in an iframe. It stays valid for 30 minutes. 2. The admin scans the QR code with WeChat, picks the Official Account and confirms the permissions. 3. WeChat returns the browser to Zernio, which redirects to `redirect_url` (or the dashboard when omitted).  On success the redirect carries `connected=wechat`, `profileId`, `accountId` and `username`. On failure it carries `error` (`wechat_access_denied`, `wechat_invalid_state` or `wechat_connection_failed`), `platform=wechat` and `error_message`.  Reconnecting the same Official Account on the same profile updates the stored connection in place. An account connected with POST /v1/connect/wechat/credentials switches to the authorization when reconnected this way.  While this flow is rolling out it answers 403 `platform_not_available_yet` for most callers; use POST /v1/connect/wechat/credentials then. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The WeChat account being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same Official Account. |  |

### Return type

[**models::GetWechatConnectUrl200Response**](getWechatConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_wechat_ip_whitelist

> models::GetWechatIpWhitelist200Response get_wechat_ip_whitelist()
Get WeChat IP whitelist

The IPs Zernio calls WeChat from. Add all of them to the Official Account's API IP whitelist before calling POST /v1/connect/wechat/credentials.

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetWechatIpWhitelist200Response**](getWechatIpWhitelist_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_whats_app_sdk_config

> models::GetWhatsAppSdkConfig200Response get_whats_app_sdk_config(x_connect_token)
Get Embedded Signup SDK config

Returns the Meta app id and Embedded Signup configuration id the Zernio-hosted signup page uses to open Meta's popup.  Integrators do not need this endpoint: start the hosted flow with `GET /v1/connect/whatsapp?signup=hosted` and send the user to the returned `authUrl`.  Authenticates with an API key or with the connect token the hosted flow issues (`X-Connect-Token` header). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**x_connect_token** | Option<**String**> | Connect token issued by the hosted signup flow, accepted instead of an API key. |  |

### Return type

[**models::GetWhatsAppSdkConfig200Response**](getWhatsAppSdkConfig_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_wix_connect_url

> models::GetWixConnectUrl200Response get_wix_connect_url(profile_id, redirect_url, reconnect_account_id)
Get Wix site install URL

Returns the Wix installer link for the Zernio app.  ### Flow  1. The user picks one of their Wix sites there and approves the app. 2. Wix returns the browser to Zernio's internal callback, which connects that site. 3. The callback redirects to `redirect_url` (or the dashboard when omitted).  ### What the account supports  Wix is a connect-only blog platform. The connected account powers the Blogs API (`/v1/accounts/{accountId}/blogs`) and does not support social posts, inbox, analytics or ads. The site needs the Wix Blog app.  Access tokens renew by themselves. Removing the Zernio app from the site in Wix disconnects the account. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The Wix site connection being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same site. |  |

### Return type

[**models::GetWixConnectUrl200Response**](getWixConnectUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_word_press_auth_url

> models::GetWordPressAuthUrl200Response get_word_press_auth_url(profile_id, redirect_url, reconnect_account_id)
Get WordPress.com OAuth connect URL

Initiates OAuth for a WordPress.com site or a Jetpack-connected site.  WordPress is a connect-only blog platform: the connected account powers the Blogs API (`/v1/accounts/{accountId}/blogs`). It does not support social posts, inbox, analytics, ads, or Shopify product operations.  ### Flow  1. Redirect the user to `authUrl`. 2. After authorization, WordPress returns the browser to Zernio's internal callback. 3. Zernio redirects to `redirect_url` (or the dashboard when omitted).  Reconnecting the same site and profile updates the stored connection in place.  ### Scopes  The consent request omits `scope` to use WordPress.com's default single-site grant. Granular scopes cannot access the `/wp/v2` article API.  Zernio checks that API before saving the connection and does not request explicit `global` authorization across all sites. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | [required] |
**redirect_url** | Option<**String**> | Custom redirect after connection. Must be an absolute http(s) URL or custom app scheme such as `myapp://callback`; relative and unsafe URLs return 400. |  |
**reconnect_account_id** | Option<**String**> | The WordPress site connection being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same site. |  |

### Return type

[**models::GetWordPressAuthUrl200Response**](getWordPressAuthUrl_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_youtube_captions

> models::GetYoutubeCaptions200Response get_youtube_captions(account_id, video_id, language, format, refresh)
Get a YouTube video transcript

Returns the caption track YouTube already holds for one of the connected channel's own videos, as plain text plus timed cues. Use it instead of downloading and transcribing the video yourself.  Auto-generated (ASR) tracks are included: YouTube serves them to the channel owner, which is what the connected account is. Uploaded tracks win over auto-generated ones when both exist for a language.  ### Caching  We store the transcript on first read and serve it from there for 30 days, so you do not need to cache it yourself. A cached read costs no YouTube quota and does not call YouTube at all.  The first read after 30 days downloads it from YouTube again, and answers an error when YouTube refuses.  - `source` tells you which happened: `youtube` when this read downloaded it, `cache` when it came from the stored copy. - Pass `refresh=true` only when the captions actually changed on YouTube, since that re-downloads.  ### Notes  - Only videos owned by this connected channel. Anything else returns 404. - `contentDetails.caption` in YouTube's own API reads `false` on videos that DO have a serving auto-generated track, so it is not a usable availability signal. Call this endpoint and handle the 404. - YouTube generates auto-captions only for videos with recognisable speech, and can take a few hours after upload to publish them. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected YouTube account. | [required] |
**video_id** | **String** | The YouTube video id (the `platformPostId` on a synced external post). | [required] |
**language** | Option<**String**> | BCP-47 language tag as YouTube labels the track. `en` also matches an `en-GB` track. Omit to take the best available track. |  |
**format** | Option<**String**> | `json` returns timed `cues`; `srt` returns the raw SubRip body instead. `text` is present either way. |  |[default to json]
**refresh** | Option<**bool**> | Re-download from YouTube instead of serving the stored copy. Spends 200 quota units. |  |[default to false]

### Return type

[**models::GetYoutubeCaptions200Response**](getYoutubeCaptions_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_youtube_playlists

> models::GetYoutubePlaylists200Response get_youtube_playlists(account_id)
List YouTube playlists

Returns the playlists available for a connected YouTube account. Use this to get a playlist ID when creating a YouTube post with the playlistId field.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |

### Return type

[**models::GetYoutubePlaylists200Response**](getYoutubePlaylists_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## handle_o_auth_callback

> handle_o_auth_callback(platform, handle_o_auth_callback_request)
Complete OAuth callback

Exchange the OAuth authorization code for tokens and connect the account to the specified profile.  Facebook, Google Business Profile, Snapchat and WhatsApp are not accepted here: their account identity is a destination chosen after OAuth, which this single-shot exchange cannot do. Connect them through the redirect flow from `GET /v1/connect/{platform}`, or, for WhatsApp Embedded Signup, through `POST /v1/connect/whatsapp/embedded-signup`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** | Social platform to complete the connect for. Discord, Slack and Telegram are absent because they are served by their own dedicated routes, documented separately.  | [required] |
**handle_o_auth_callback_request** | [**HandleOAuthCallbackRequest**](HandleOAuthCallbackRequest.md) |  | [required] |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## initiate_telegram_connect

> models::InitiateTelegramConnect200Response initiate_telegram_connect(initiate_telegram_connect_request)
Connect Telegram directly

Connect a Telegram channel/group directly using the chat ID. Alternative to the access code flow. The bot must already be an admin in the channel/group.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**initiate_telegram_connect_request** | [**InitiateTelegramConnectRequest**](InitiateTelegramConnectRequest.md) |  | [required] |

### Return type

[**models::InitiateTelegramConnect200Response**](initiateTelegramConnect_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_campaign_manager_profiles

> models::ListCampaignManagerProfiles200Response list_campaign_manager_profiles(pending_data_token)
List Campaign Manager 360 profiles for a pending connect

For headless flows: lists the Campaign Manager 360 user profiles (one per CM360 account) of a pending connect, so you can show your own picker.  - Listing does not consume the token. - A headless token is honored only together with your API key (or connect token) for the same profile. - It expires after one hour. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**pending_data_token** | **String** | Token from the headless redirect. | [required] |

### Return type

[**models::ListCampaignManagerProfiles200Response**](listCampaignManagerProfiles_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_connect_custom_domains

> models::ListConnectCustomDomains200Response list_connect_custom_domains()
List the workspace's custom domains

The custom domains of the workspace the request acts in. A custom domain puts the hosted connect screens (the welcome screen and the result screen) on your own subdomain, such as `connect.yourbrand.com`, instead of zernio.com.  A workspace has at most one today; the list leaves room for more. Guide: [Use your own domain for connect](https://docs.zernio.com/guides/custom-domains).

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ListConnectCustomDomains200Response**](listConnectCustomDomains_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_facebook_pages

> models::ListFacebookPages200Response list_facebook_pages(profile_id, temp_token, x_temp_token, connect_flow, selection_token)
List Facebook pages

Lists the Facebook Pages a user can pick from after signing in, so they can choose which Page to connect.  ### Authorization by flow  - Classic connections require profileId and tempToken from the OAuth redirect. - Headless connections use X-Connect-Token. - The dashboard business-login picker instead sends only selectionToken, an encrypted grant valid for ten minutes. This requires the initiating user and current profile access, and returns only Page IDs and names.  X-Connect-Token cannot authorize business selection. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | Profile ID from your classic connection flow. Required with tempToken. |  |
**temp_token** | Option<**String**> | Temporary Facebook access token from the classic OAuth callback. Required with profileId unless sent in the X-Temp-Token header. |  |
**x_temp_token** | Option<**String**> | The OAuth user token, in place of the tempToken query parameter. Prefer it: a query string is written to request logs along the way. |  |
**connect_flow** | Option<**String**> | Set by the Zernio-hosted picker, whose user token stays in an httpOnly cookie. Integrators send tempToken instead. |  |
**selection_token** | Option<**String**> | Encrypted dashboard business-login grant. Send alone instead of profileId and tempToken. Expires after ten minutes. |  |

### Return type

[**models::ListFacebookPages200Response**](listFacebookPages_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_google_analytics_properties

> models::ListGoogleAnalyticsProperties200Response list_google_analytics_properties(pending_data_token)
List Google Analytics properties for a pending connect

For headless flows: lists the GA4 properties of a pending Google Analytics connect, so you can show your own picker.  ### Flow  1. The connect started with `redirect_url=...?headless=true`, and the Google account can read several GA4 properties. 2. Zernio redirects to your `redirect_url` with `step=select_property`, `profileId`, `platform=googleanalytics` and a `pendingDataToken`. 3. Call this to list the properties and show your own picker. 4. Call `POST /v1/connect/googleanalytics/select-property`.  ### Token  - Listing does not consume the token. - A headless token passes through your own URLs, so it is honored only together with your API key (or connect token) for the same profile. - It expires after one hour. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**pending_data_token** | **String** | Token from the headless redirect. | [required] |

### Return type

[**models::ListGoogleAnalyticsProperties200Response**](listGoogleAnalyticsProperties_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_google_business_categories

> models::ListGoogleBusinessCategories200Response list_google_business_categories(account_id, region_code, language_code, query, page_token)
List Google Business Profile categories

Lists the business categories Google accepts for a region, localized to `languageCode`. Use the returned `name` (e.g. `categories/gcid:afghani_restaurant`) as the primary category when creating or updating a location.  Not location-scoped: works for a Google Business Profile account that has no location yet.  `query` matches only the START of the display name in `languageCode` (`Restaurante` returns `Restaurante afgano`, but `afgano` returns nothing). Results are paginated with `nextPageToken`, 100 per page. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The Zernio account ID (from /v1/accounts) | [required] |
**region_code** | **String** | CLDR region code the categories are relevant for (e.g. \"US\", \"ES\"). | [required] |
**language_code** | **String** | BCP-47 language code the category names are returned in (e.g. \"en\", \"es\"). | [required] |
**query** | Option<**String**> | Prefix of the localized category display name. |  |
**page_token** | Option<**String**> | Pagination token from a previous response's nextPageToken field. |  |

### Return type

[**models::ListGoogleBusinessCategories200Response**](listGoogleBusinessCategories_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_google_business_locations

> models::ListGoogleBusinessLocations200Response list_google_business_locations(profile_id, pending_data_token, temp_token, search, filter)
List Google Business Profile locations

For headless flows. Returns the list of Google Business Profile locations the user can manage. Use pendingDataToken (from the OAuth callback redirect) to list locations without consuming the token, so it remains available for select-location. Use X-Connect-Token header if connecting via API key. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | Profile ID from your connection flow. Required for auth validation when provided. |  |
**pending_data_token** | Option<**String**> | Token from the OAuth callback redirect. Preferred over tempToken because it preserves server-side token storage. One of pendingDataToken or tempToken is required. |  |
**temp_token** | Option<**String**> | Legacy. Direct Google access token. Use pendingDataToken instead when available. |  |
**search** | Option<**String**> | Free-text search on the business name, applied server-side by Google. Use this for accounts that own many locations (the response is bounded, see hasMore) so the user can find a specific location without loading the full list.  |  |
**filter** | Option<**String**> | Raw Google Business Information API filter expression (advanced; takes precedence over search). Supports fields such as title, storeCode, storefront_address.postal_code, labels and categories, e.g. storeCode=\"LH279411\". See Google's \"Work with location data\" guide.  |  |

### Return type

[**models::ListGoogleBusinessLocations200Response**](listGoogleBusinessLocations_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_google_search_console_sites

> models::ListGoogleSearchConsoleSites200Response list_google_search_console_sites(pending_data_token)
List Search Console sites for a pending connect

For headless flows: lists the verified Search Console sites of a pending connect, so you can show your own picker.  ### Flow  1. The connect started with `redirect_url=...?headless=true`, and the Google account has several verified sites. 2. Zernio redirects to your `redirect_url` with `step=select_site`, `profileId`, `platform=googlesearchconsole` and a `pendingDataToken`. 3. Call this to list the sites and show your own picker. 4. Call `POST /v1/connect/googlesearchconsole/select-site`.  ### Token  - Listing does not consume the token. - A headless token passes through your own URLs, so it is honored only together with your API key (or connect token) for the same profile. - It expires after one hour. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**pending_data_token** | **String** | Token from the headless redirect. | [required] |

### Return type

[**models::ListGoogleSearchConsoleSites200Response**](listGoogleSearchConsoleSites_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_instagram_pages

> models::ListInstagramPages200Response list_instagram_pages(profile_id, temp_token, x_temp_token, connect_flow)
List Pages with a linked Instagram account

Completes the `loginMethod=facebook_login` Instagram flow, i.e. \"Instagram API with Facebook Login\".  ### Flow  1. The user authorizes on Facebook. 2. Extract `tempToken` from the redirect params (headless mode adds `step=select_account`). 3. Pass it here to list the Facebook Pages they manage.  Only Pages that have a linked Instagram professional account are returned, so an empty array means the user has no eligible Page. Use the X-Connect-Token header if connecting via API key.  Not used by the default `instagram_login` flow, which creates the account without a selection step. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Profile ID from your connection flow | [required] |
**temp_token** | Option<**String**> | Long-lived Facebook user access token from the OAuth callback redirect. Required unless sent in the X-Temp-Token header. |  |
**x_temp_token** | Option<**String**> | The OAuth user token, in place of the tempToken query parameter. Prefer it: a query string is written to request logs along the way. |  |
**connect_flow** | Option<**String**> | Set by the Zernio-hosted picker, whose user token stays in an httpOnly cookie. Integrators send tempToken instead. |  |

### Return type

[**models::ListInstagramPages200Response**](listInstagramPages_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_linked_in_organizations

> models::ListLinkedInOrganizations200Response list_linked_in_organizations(org_ids, temp_token, x_temp_token)
List LinkedIn orgs

Fetch full LinkedIn organization details (logos, vanity names, websites) for custom UI. No authentication required, only the tempToken from OAuth.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_ids** | **String** | Comma-separated list of organization IDs to fetch details for (max 100) | [required] |
**temp_token** | Option<**String**> | The temporary LinkedIn access token from the OAuth redirect. Required unless sent in the X-Temp-Token header. |  |
**x_temp_token** | Option<**String**> | The OAuth user token, in place of the tempToken query parameter. Prefer it: a query string is written to request logs along the way. |  |

### Return type

[**models::ListLinkedInOrganizations200Response**](listLinkedInOrganizations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_o_auth_apps

> models::ListOAuthApps200Response list_o_auth_apps(limit, cursor)
List your OAuth apps

Lists your own OAuth apps on social platforms. Add as many as you need, any number per platform.  A connect runs on one when it passes its id as `oauthAppId`. The consent screen then shows your app's name and logo, and the platform's rate limits and quotas are your app's.  Also lists, in `platforms`, which platforms accept your own app and what to set up on each.  Pages are ordered by id: pass `pagination.nextCursor` back as `cursor` until it is null.  Like every OAuth-app call, it needs the account owner or a full-access team member, on a session or a full-scope API key. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | `pagination.nextCursor` from the previous page. |  |

### Return type

[**models::ListOAuthApps200Response**](listOAuthApps_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_org_connection_users

> models::ListOrgConnectionUsers200Response list_org_connection_users(org_connection_id, cursor)
List an organization's users

The organization's users, 100 per page, with whether each is allowed and the `accountId` of those already added.  Google needs `adminEmail` on the connection and the directory scope delegated. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_connection_id** | **String** |  | [required] |
**cursor** | Option<**String**> |  |  |

### Return type

[**models::ListOrgConnectionUsers200Response**](listOrgConnectionUsers_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_org_connections

> models::ListOrgConnections200Response list_org_connections(profile_id)
List organization connections

The Google Workspace and Microsoft 365 organization connections, newest first. Pass `profileId` to list one profile; omit it to list every profile the API key can access (a profile-restricted key or team member only sees its own profiles).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | Limit the list to one profile. Omit to list across every accessible profile. |  |

### Return type

[**models::ListOrgConnections200Response**](listOrgConnections_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_pinterest_boards_for_selection

> models::ListPinterestBoardsForSelection200Response list_pinterest_boards_for_selection(x_connect_token, profile_id, temp_token)
List Pinterest boards

For headless flows. Returns Pinterest boards the user can post to. Use X-Connect-Token from the redirect URL.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**x_connect_token** | **String** | Short-lived connect token from the OAuth redirect | [required] |
**profile_id** | **String** | Your Zernio profile ID | [required] |
**temp_token** | **String** | Temporary Pinterest access token from the OAuth callback redirect | [required] |

### Return type

[**models::ListPinterestBoardsForSelection200Response**](listPinterestBoardsForSelection_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_slack_channels

> models::ListSlackChannels200Response list_slack_channels(profile_id, pending_data_token, account_id, redirect_url, scopes, purpose)
List Slack channels for the channel picker

Serves the channel picker of the Slack connect flow. Slack's OAuth installs the bot into a workspace, not a channel, so after the redirect the caller lists the workspace's channels here and finalizes one with `POST /v1/connect/slack`.  Served by a dedicated route that shadows `GET /v1/connect/{platform}` for `slack`.  ### Parameters  Send exactly one of:  - `pendingDataToken`: first connect. The nonce from the OAuth redirect, bound to the same `profileId`. - `accountId`: add another channel to a workspace already connected. The existing Slack account's workspace token is reused, no re-OAuth.  With neither, the endpoint behaves like `GET /v1/connect/{platform}` and returns `authUrl` and `state` to start the OAuth flow.  ### Channels  Channels are read live from Slack (`conversations.list`, public and private, archived excluded, up to 2,000).  `isMember` says whether the Zernio bot is already in the channel. A public channel is joined automatically on finalize; a private one must be invited (`/invite @Zernio`) first. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | Zernio profile the channel account will belong to. Must match the profile the OAuth flow was started on when `pendingDataToken` is used. | [required] |
**pending_data_token** | Option<**String**> | Nonce from the OAuth redirect (first connect). |  |
**account_id** | Option<**String**> | Existing active Slack account (yours or a team member's) whose workspace token is reused. |  |
**redirect_url** | Option<**String**> | Start-OAuth mode only: where to send the user after the connect completes. `redirectUrl` is accepted as an alias. |  |
**scopes** | Option<**String**> | Start-OAuth mode only. Comma-separated permission areas to request instead of the full Slack scope set, same semantics as `scopes` on `GET /v1/connect/{platform}`. Omit it to request everything.  - `posting`: installs the bot with the channel scopes it needs to post. - `messaging`: adds the history, DM and reaction scopes the inbox reads. - `analytics`, `comments`, `ads`: add nothing on Slack.  |  |
**purpose** | Option<**String**> | Start-OAuth mode only. Connect the account for notifications only. Slack and Telegram only: `GET /v1/connect/{platform}` returns 400 for any other platform, and other platforms' own connect endpoints ignore it.  The account is free, receives Zernio notifications, and cannot publish. To publish with it, connect it again without `purpose`. Refused with 400 when the channel or chat is already connected for publishing: connect a separate one for notifications.  Adding another channel with `accountId` keeps the notifications-only setting of the account whose workspace token it reuses.  |  |

### Return type

[**models::ListSlackChannels200Response**](listSlackChannels_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_snapchat_profiles

> models::ListSnapchatProfiles200Response list_snapchat_profiles(x_connect_token, profile_id, temp_token)
List Snapchat profiles

For headless flows. Returns Snapchat Public Profiles the user can post to. Use X-Connect-Token from the redirect URL.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**x_connect_token** | **String** | Short-lived connect token from the OAuth redirect | [required] |
**profile_id** | **String** | Your Zernio profile ID | [required] |
**temp_token** | **String** | Temporary Snapchat access token from the OAuth callback redirect | [required] |

### Return type

[**models::ListSnapchatProfiles200Response**](listSnapchatProfiles_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_whats_app_phone_numbers

> models::ListWhatsAppPhoneNumbers200Response list_whats_app_phone_numbers(profile_id, temp_token, x_temp_token, connect_flow, x_connect_token)
List numbers for selection

Fetch the WhatsApp phone numbers available across the user's WhatsApp Business Accounts (WABAs) after a headless OAuth flow.  WhatsApp OAuth grants access at the WABA level. When a connected WABA has 2 or more phone numbers, you must call this endpoint to list them and then `POST /v1/connect/whatsapp/select-phone-number` to bind one to the Zernio profile. Single-phone WABAs auto-complete during the OAuth callback and never reach this endpoint.  Use the `profileId` and `tempToken` returned in the headless redirect (`step=select_phone_number`).  Alternative: if you already know `wabaId` and `phoneNumberId` (e.g. from Meta Business Suite), use `connectWhatsAppCredentials` instead, which skips this two-step flow. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** | The Zernio profile ID from the headless redirect | [required] |
**temp_token** | Option<**String**> | The temporary access token from the headless redirect. Required unless sent in the X-Temp-Token header. |  |
**x_temp_token** | Option<**String**> | The OAuth user token, in place of the tempToken query parameter. Prefer it: a query string is written to request logs along the way. |  |
**connect_flow** | Option<**String**> | Set by the Zernio-hosted picker, whose user token stays in an httpOnly cookie. Integrators send tempToken instead. |  |
**x_connect_token** | Option<**String**> | Alternative auth for API users' end customers (used when the bearer token is scoped to a different user) |  |

### Return type

[**models::ListWhatsAppPhoneNumbers200Response**](listWhatsAppPhoneNumbers_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## resync_page_webhook_subscription

> models::ResyncPageWebhookSubscription200Response resync_page_webhook_subscription(account_id)
Re-subscribe an account to Zernio's webhooks

Re-sends the full field set to Meta and returns the subscription read back afterwards. Meta only honours the field set sent at subscribe time, so a Page connected before a field existed stays without it until this runs. The response reflects what Meta actually granted, not what was requested.  For an Instagram account connected through Instagram Login, Meta can keep listing a subscription while delivering nothing, and re-sending the fields over it changes nothing. So this call deletes the subscription and creates it again, and `recreated` is true when the record id moved.  Events can be missed during the short window in between, so use it when delivery has stopped, not periodically. An Instagram account connected through Facebook Login returns 409. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |

### Return type

[**models::ResyncPageWebhookSubscription200Response**](resyncPageWebhookSubscription_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## search_google_business_locations

> models::SearchGoogleBusinessLocations200Response search_google_business_locations(account_id, search_google_business_locations_request)
Search existing Google listings

Searches Google Maps for listings that match a business name or a partial location, so you can check whether the business already exists before creating a new listing.  Not location-scoped: works for a Google Business Profile account that has no location yet.  Send exactly one of `query` (free text) or `location` (a partial location with at least `title`). Google returns at most 10 matches and does not paginate.  `requestAdminRightsUri` is present only when the listing is already claimed; send the business owner there to request admin rights instead of creating a duplicate. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The Zernio account ID (from /v1/accounts) | [required] |
**search_google_business_locations_request** | [**SearchGoogleBusinessLocationsRequest**](SearchGoogleBusinessLocationsRequest.md) |  | [required] |

### Return type

[**models::SearchGoogleBusinessLocations200Response**](searchGoogleBusinessLocations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_campaign_manager_profile

> models::SelectCampaignManagerProfile200Response select_campaign_manager_profile(select_campaign_manager_profile_request)
Connect the chosen Campaign Manager 360 profile

For headless flows. Connects the CM360 user profile the user picked as a `campaignmanager360` account and returns where to send the user next.  Consumes the `pendingDataToken`; a refused or failed attempt leaves it usable for a retry. Send your API key (or connect token) for the same profile with a headless token. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_campaign_manager_profile_request** | [**SelectCampaignManagerProfileRequest**](SelectCampaignManagerProfileRequest.md) |  | [required] |

### Return type

[**models::SelectCampaignManagerProfile200Response**](selectCampaignManagerProfile_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_facebook_page

> models::SelectFacebookPage200Response select_facebook_page(select_facebook_page_request)
Select Facebook page

Connects the Facebook Page the user picked after signing in, completing the Facebook or Meta Ads connection.  ### Two ways to call it  - Classic Facebook Page connection: send profileId, pageId, tempToken and userProfile. Use X-Connect-Token for headless connections. - Dashboard business-login picker: send only selectionToken and pageId to complete a Meta Ads connection.  ### Business selection  The server verifies the initiating user, profile access, current grants and connection eligibility. The profile, platform token, ad-account scope and return URL come only from the encrypted grant.  Business selection requires a session or bearer authentication for the initiating user; X-Connect-Token is not accepted.  It returns redirect_url with connected=metaads on success or an eligibility error redirect. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_facebook_page_request** | [**SelectFacebookPageRequest**](SelectFacebookPageRequest.md) |  | [required] |

### Return type

[**models::SelectFacebookPage200Response**](selectFacebookPage_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_google_analytics_property

> models::SelectGoogleAnalyticsProperty200Response select_google_analytics_property(select_google_analytics_property_request)
Connect the chosen Google Analytics property

For headless flows. Connects the property the user picked as a `googleanalytics` account and returns where to send the user next.  - On success: your `redirect_url` with `connected=googleanalytics`, `profileId`, `accountId` and `username`. - When the connect was refused (for example a billing block): an `error`.  Consumes the `pendingDataToken`; a refused or failed attempt leaves it usable for a retry.  Send your API key (or connect token) for the same profile with a headless token. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_google_analytics_property_request** | [**SelectGoogleAnalyticsPropertyRequest**](SelectGoogleAnalyticsPropertyRequest.md) |  | [required] |

### Return type

[**models::SelectGoogleAnalyticsProperty200Response**](selectGoogleAnalyticsProperty_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_google_business_location

> models::SelectGoogleBusinessLocation200Response select_google_business_location(select_google_business_location_request)
Select Google Business Profile location

Complete the headless Google Business Profile flow by saving the user's selected location. The pendingDataToken is returned in your redirect URL after OAuth completes (step=select_location). Tokens and profile data are stored server-side, so only the pendingDataToken is needed here. Use X-Connect-Token header if connecting via API key. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_google_business_location_request** | [**SelectGoogleBusinessLocationRequest**](SelectGoogleBusinessLocationRequest.md) |  | [required] |

### Return type

[**models::SelectGoogleBusinessLocation200Response**](selectGoogleBusinessLocation_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_google_search_console_site

> models::SelectGoogleSearchConsoleSite200Response select_google_search_console_site(select_google_search_console_site_request)
Connect the chosen Search Console site

For headless flows. Connects the site the user picked as a `googlesearchconsole` account and returns where to send the user next.  - On success: your `redirect_url` with `connected=googlesearchconsole`, `profileId`, `accountId` and `username`. - When the connect was refused (for example a billing block): an `error`.  Consumes the `pendingDataToken`; a refused or failed attempt leaves it usable for a retry.  Send your API key (or connect token) for the same profile with a headless token. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_google_search_console_site_request** | [**SelectGoogleSearchConsoleSiteRequest**](SelectGoogleSearchConsoleSiteRequest.md) |  | [required] |

### Return type

[**models::SelectGoogleSearchConsoleSite200Response**](selectGoogleSearchConsoleSite_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_instagram_account

> models::SelectInstagramAccount200Response select_instagram_account(select_instagram_account_request)
Select the Page whose Instagram account to connect

Saves the selected Page as an Instagram account connected via Facebook Login. The Page access token becomes the account's access token, so every Instagram call for it runs against the Facebook Graph host.  A different Instagram account is added next to any already connected on the profile; picking one already connected refreshes it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_instagram_account_request** | [**SelectInstagramAccountRequest**](SelectInstagramAccountRequest.md) |  | [required] |

### Return type

[**models::SelectInstagramAccount200Response**](selectInstagramAccount_200_response.md)

### Authorization

[connectToken](../README.md#connectToken), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_linked_in_organization

> models::SelectLinkedInOrganization200Response select_linked_in_organization(select_linked_in_organization_request)
Select LinkedIn org

Complete the LinkedIn connection flow. Set accountType to \"personal\" or \"organization\" to connect as a company page. Use X-Connect-Token if connecting via API key.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_linked_in_organization_request** | [**SelectLinkedInOrganizationRequest**](SelectLinkedInOrganizationRequest.md) |  | [required] |

### Return type

[**models::SelectLinkedInOrganization200Response**](selectLinkedInOrganization_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_pinterest_board

> models::SelectPinterestBoard200Response select_pinterest_board(select_pinterest_board_request)
Select Pinterest board

Complete the Pinterest connection flow. After OAuth, use this endpoint to save the selected board and complete the account connection. Use the X-Connect-Token header if you initiated the connection via API key. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_pinterest_board_request** | [**SelectPinterestBoardRequest**](SelectPinterestBoardRequest.md) |  | [required] |

### Return type

[**models::SelectPinterestBoard200Response**](selectPinterestBoard_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## select_snapchat_profile

> models::SelectSnapchatProfile200Response select_snapchat_profile(select_snapchat_profile_request, x_connect_token)
Select Snapchat profile

Complete the Snapchat connection flow by saving the selected Public Profile. Snapchat requires a Public Profile to publish content. Use X-Connect-Token if connecting via API key.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**select_snapchat_profile_request** | [**SelectSnapchatProfileRequest**](SelectSnapchatProfileRequest.md) |  | [required] |
**x_connect_token** | Option<**String**> | Short-lived connect token from the OAuth redirect (for API users) |  |

### Return type

[**models::SelectSnapchatProfile200Response**](selectSnapchatProfile_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## set_reddit_post_flair

> models::UpdateYoutubeDefaultPlaylist200Response set_reddit_post_flair(account_id, set_reddit_post_flair_request)
Set Reddit post flair

Temporarily unavailable: Reddit has blocked third-party apps from its API, so this endpoint returns 503 `PLATFORM_DISABLED` until Reddit restores access. Reddit Ads is not affected.  Applies a flair to a post the connected account already published. Use the GET on this path to list the available `flairTemplateId` values for the subreddit.  Flair can also be set at submit time by passing `flairId` in `platformSpecificData` when creating the post. This endpoint is for changing it afterwards.  The subreddit must allow users to select their own post flair. Setting flair on another user's post requires moderator permissions, which Zernio does not request. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of the Reddit account that owns the post | [required] |
**set_reddit_post_flair_request** | [**SetRedditPostFlairRequest**](SetRedditPostFlairRequest.md) |  | [required] |

### Return type

[**models::UpdateYoutubeDefaultPlaylist200Response**](updateYoutubeDefaultPlaylist_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## start_microsoft_admin_consent

> models::StartMicrosoftAdminConsent200Response start_microsoft_admin_consent(account_id, redirect_url)
Admin-consent link for a Microsoft tenant

Returns the Microsoft Entra admin-consent link for the app, so a tenant administrator can grant mail or calendar access.  Some Microsoft 365 tenants let no user grant mail or calendar access themselves. The API then answers 412 `admin_consent_required` with `details.adminConsentUrl`, a ready admin-consent link.  This endpoint mints a fresh one (each is valid for one hour) and lets you choose `redirectUrl`.  ### Flow  1. A tenant administrator opens the link and approves. 2. They are sent to `redirectUrl` with `adminConsent=granted&tenant=…` (or `adminConsent=denied&error=…`). 3. The grant is recorded on the account, and later requests succeed without a reconnect. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**redirect_url** | Option<**String**> | Where to send the administrator afterwards. |  |

### Return type

[**models::StartMicrosoftAdminConsent200Response**](startMicrosoftAdminConsent_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## test_o_auth_app

> models::CreateOAuthApp201Response test_o_auth_app(app_id)
Check an OAuth app's keys

Checks the saved keys with the platform again and records the outcome in `status` and `lastError`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |

### Return type

[**models::CreateOAuthApp201Response**](createOAuthApp_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_connect_custom_domain

> models::CreateConnectCustomDomain201Response update_connect_custom_domain(domain_id, update_connect_custom_domain_request)
Turn a custom domain on or off for connect

With `connectEnabled` true, new connect links open on the domain once it is active; with false they open on zernio.com again. Links already sent keep working. Requires the workspace settings permission (owner or admin).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**domain_id** | **String** | The custom domain's id. | [required] |
**update_connect_custom_domain_request** | [**UpdateConnectCustomDomainRequest**](UpdateConnectCustomDomainRequest.md) |  | [required] |

### Return type

[**models::CreateConnectCustomDomain201Response**](createConnectCustomDomain_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_connect_welcome_screen

> models::ConnectWelcomeScreen update_connect_welcome_screen(update_connect_welcome_screen_request)
Save the welcome screen

Replaces the workspace's welcome screen settings: a field left out is cleared. Only the account owner or a full-access team member can save, and not with a profile-scoped API key. Parameters sent on a connect call still win over these values for that call.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_connect_welcome_screen_request** | [**UpdateConnectWelcomeScreenRequest**](UpdateConnectWelcomeScreenRequest.md) |  | [required] |

### Return type

[**models::ConnectWelcomeScreen**](ConnectWelcomeScreen.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_facebook_page

> models::UpdateFacebookPage200Response update_facebook_page(account_id, update_facebook_page_request)
Update Facebook page

Switch which Facebook Page is active for a connected account.  - `facebook` account: changes the Page posts publish to. - Facebook Login for Business `metaads` connection: changes the default Page ads run as (and the Page whose leads are ingested). - Classic `metaads` connection: has no default Page and answers 400. Pass `pageId` per ad on POST /v1/ads/create instead.  The Page must be in the list returned by GET (use refresh=true to pick up newly granted Pages).  Switching a `facebook` account to another Page permanently deletes what Zernio stored for the previous Page:  - Conversations and messages, and the contacts only this account had. - Synced posts and the follower history. - The account's place in its account groups. A group left empty is deleted.  Scheduled posts are kept, and publish to the new Page unless they set `pageId`.  Switching back does not restore it: Zernio can only import again what Facebook still returns. To keep both Pages, connect the second one as its own account ([pricing](https://docs.zernio.com/pricing/social#connected-accounts)). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**update_facebook_page_request** | [**UpdateFacebookPageRequest**](UpdateFacebookPageRequest.md) |  | [required] |

### Return type

[**models::UpdateFacebookPage200Response**](updateFacebookPage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_gmb_location

> models::UpdateGmbLocation200Response update_gmb_location(account_id, update_gmb_location_request)
Update Google Business Profile location

Switch which Google Business Profile location is active for a connected account.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**update_gmb_location_request** | [**UpdateGmbLocationRequest**](UpdateGmbLocationRequest.md) |  | [required] |

### Return type

[**models::UpdateGmbLocation200Response**](updateGmbLocation_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_linked_in_organization

> models::UpdateLinkedInOrganization200Response update_linked_in_organization(account_id, update_linked_in_organization_request)
Switch LinkedIn account type

Switch a LinkedIn account between personal profile and organization (company page) posting.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**update_linked_in_organization_request** | [**UpdateLinkedInOrganizationRequest**](UpdateLinkedInOrganizationRequest.md) |  | [required] |

### Return type

[**models::UpdateLinkedInOrganization200Response**](updateLinkedInOrganization_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_o_auth_app

> models::CreateOAuthApp201Response update_o_auth_app(app_id, update_o_auth_app_request)
Update an OAuth app

Renames the app or rotates its secret.  A new secret is checked with the platform before it is saved, and takes effect for every account on the app at once; their tokens keep working.  The client ID cannot change: a different client ID is a different app, so add it and reconnect the accounts through it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**app_id** | **String** |  | [required] |
**update_o_auth_app_request** | [**UpdateOAuthAppRequest**](UpdateOAuthAppRequest.md) |  | [required] |

### Return type

[**models::CreateOAuthApp201Response**](createOAuthApp_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_org_connection

> models::CreateGoogleOrgConnection201Response update_org_connection(org_connection_id, update_org_connection_request)
Update an organization connection

Changes the allowlist or the Google directory admin.  Mailboxes already added that a narrowed allowlist excludes answer `401` `reconnect_required` until it includes them again. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_connection_id** | **String** |  | [required] |
**update_org_connection_request** | [**UpdateOrgConnectionRequest**](UpdateOrgConnectionRequest.md) |  | [required] |

### Return type

[**models::CreateGoogleOrgConnection201Response**](createGoogleOrgConnection_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_pinterest_boards

> models::ConnectBlueskyCredentials200Response update_pinterest_boards(account_id, update_pinterest_boards_request)
Set default Pinterest board

Sets the default board used when publishing pins for this account.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**update_pinterest_boards_request** | [**UpdatePinterestBoardsRequest**](UpdatePinterestBoardsRequest.md) |  | [required] |

### Return type

[**models::ConnectBlueskyCredentials200Response**](connectBlueskyCredentials_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_reddit_subreddits

> models::UpdateYoutubeDefaultPlaylist200Response update_reddit_subreddits(account_id, update_reddit_subreddits_request)
Set default subreddit

Temporarily unavailable: Reddit has blocked third-party apps from its API, so this endpoint returns 503 `PLATFORM_DISABLED` until Reddit restores access. Reddit Ads is not affected.  Sets the default subreddit used when publishing posts for this Reddit account. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**update_reddit_subreddits_request** | [**UpdateRedditSubredditsRequest**](UpdateRedditSubredditsRequest.md) |  | [required] |

### Return type

[**models::UpdateYoutubeDefaultPlaylist200Response**](updateYoutubeDefaultPlaylist_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_youtube_default_playlist

> models::UpdateYoutubeDefaultPlaylist200Response update_youtube_default_playlist(account_id, update_youtube_default_playlist_request)
Set default YouTube playlist

Sets the default playlist used when publishing videos for this account. When a post does not specify a playlistId, the default playlist is not automatically used (it is stored for client-side convenience).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**update_youtube_default_playlist_request** | [**UpdateYoutubeDefaultPlaylistRequest**](UpdateYoutubeDefaultPlaylistRequest.md) |  | [required] |

### Return type

[**models::UpdateYoutubeDefaultPlaylist200Response**](updateYoutubeDefaultPlaylist_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verify_connect_custom_domain

> models::CreateConnectCustomDomain201Response verify_connect_custom_domain(domain_id)
Check a custom domain's DNS records now

Looks for the DNS records right away instead of waiting for the hourly check, and asks the certificate authority to validate again. Calls within 30 seconds of the last check answer that check.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**domain_id** | **String** | The custom domain's id. | [required] |

### Return type

[**models::CreateConnectCustomDomain201Response**](createConnectCustomDomain_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verify_org_connection

> models::CreateGoogleOrgConnection201Response verify_org_connection(org_connection_id, verify_org_connection_request)
Verify an organization connection

Checks the administrator's grant and activates the connection.  Google: the domain's TXT record and a token for `email` with every delegated scope. Microsoft: a tenant token carrying every application permission the areas need.  `409` `org_grant_incomplete` says what is still missing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_connection_id** | **String** |  | [required] |
**verify_org_connection_request** | Option<[**VerifyOrgConnectionRequest**](VerifyOrgConnectionRequest.md)> |  |  |

### Return type

[**models::CreateGoogleOrgConnection201Response**](createGoogleOrgConnection_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## vote_reddit_thing

> models::UpdateYoutubeDefaultPlaylist200Response vote_reddit_thing(account_id, vote_reddit_thing_request)
Vote on a Reddit post or comment

Temporarily unavailable: Reddit has blocked third-party apps from its API, so this endpoint returns 503 `PLATFORM_DISABLED` until Reddit restores access. Reddit Ads is not affected.  Cast, change, or clear the connected account's vote on a Reddit post or comment.  ### Reddit requires that votes be cast by humans  Reddit's API terms permit a client to proxy a human's action one-for-one, and prohibit a bot from deciding how to vote or from amplifying a human's vote.  Call this endpoint only in direct response to an explicit action by the account owner. Automated or agent-decided voting is vote manipulation and puts API access at risk. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ID of the Reddit account casting the vote | [required] |
**vote_reddit_thing_request** | [**VoteRedditThingRequest**](VoteRedditThingRequest.md) |  | [required] |

### Return type

[**models::UpdateYoutubeDefaultPlaylist200Response**](updateYoutubeDefaultPlaylist_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

