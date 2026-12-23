# \CalendarApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**calendar_availability**](CalendarApi.md#calendar_availability) | **POST** /v1/calendar/availability | Find meeting slots across accounts
[**calendar_free_busy**](CalendarApi.md#calendar_free_busy) | **POST** /v1/calendar/free-busy | Busy blocks for one or more accounts
[**create_calendar_event**](CalendarApi.md#create_calendar_event) | **POST** /v1/calendar/events | Create an event
[**delete_calendar_event**](CalendarApi.md#delete_calendar_event) | **DELETE** /v1/calendar/events/{eventId} | Delete an event
[**get_calendar_event**](CalendarApi.md#get_calendar_event) | **GET** /v1/calendar/events/{eventId} | Get an event
[**list_calendar_event_instances**](CalendarApi.md#list_calendar_event_instances) | **GET** /v1/calendar/events/{eventId}/instances | List the occurrences of a recurring event
[**list_calendar_events**](CalendarApi.md#list_calendar_events) | **GET** /v1/calendar/events | List events in a window
[**list_calendars**](CalendarApi.md#list_calendars) | **GET** /v1/calendar/calendars | List calendars
[**rsvp_calendar_event**](CalendarApi.md#rsvp_calendar_event) | **POST** /v1/calendar/events/{eventId}/rsvp | Respond to an invitation
[**update_calendar_event**](CalendarApi.md#update_calendar_event) | **PATCH** /v1/calendar/events/{eventId} | Update an event



## calendar_availability

> models::CalendarAvailability200Response calendar_availability(calendar_availability_request)
Find meeting slots across accounts

Slots of `durationMinutes` every `intervalMinutes` between `from` and `to` that are free for every participant (`collective`) or for at least one (`max_availability`). Buffers pad the participants' existing meetings. Open hours are evaluated in each participant's own timezone; `defaultOpenHours` applies to participants without their own.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**calendar_availability_request** | [**CalendarAvailabilityRequest**](CalendarAvailabilityRequest.md) |  | [required] |

### Return type

[**models::CalendarAvailability200Response**](calendarAvailability_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## calendar_free_busy

> models::CalendarFreeBusy200Response calendar_free_busy(calendar_free_busy_request)
Busy blocks for one or more accounts

Reads busy time for up to 10 connected accounts, Google and Microsoft mixed, in parallel.  By default a Google account reads every calendar shown in Google Calendar, and a Microsoft account reads the mailbox's schedule. Name calendars with `accounts[].calendarIds`.  Check coworkers who never connected with `accounts[].emails`, read through that account (Google: up to 50 calendars and addresses per account; Microsoft: up to 19 coworkers, work accounts only).  An account that cannot be read gets `busy: null` and an `error`, and the others still answer. When no account can be read, the first error is returned as the response. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**calendar_free_busy_request** | [**CalendarFreeBusyRequest**](CalendarFreeBusyRequest.md) |  | [required] |

### Return type

[**models::CalendarFreeBusy200Response**](calendarFreeBusy_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_calendar_event

> models::CreateCalendarEvent201Response create_calendar_event(create_calendar_event_request)
Create an event

Creates a calendar event. Conferencing and recurrence behave differently on Microsoft and Google accounts.  ### Microsoft accounts  - `conferencing: teams` adds a Teams meeting. The created event comes back with `conferencing: null` when the tenant has no Teams (the EEA Business Basic SKUs ship without it). - `google_meet` is rejected with 400 (`param: conferencing`).  ### Google accounts  - `conferencing: google_meet` adds a Meet link. - `teams` is rejected with 400. - `recurrence` accepts any RRULE Google Calendar supports.  ### Zoom meetings  - `conferencing: zoom` (or `{ \"provider\": \"zoom\", \"zoomAccountId\": \"...\" }`) works on both Google Calendar and Outlook timed events after a Zoom account is connected (`GET /v1/connect/zoom` or `https://zernio.com/connect/zoom`). - Moving or renaming an event makes a best-effort Zoom update; deleting it makes a best-effort Zoom delete request. If Zoom's API call fails, the calendar event still saves or deletes, and the meeting can remain stale or active. - All-day events cannot carry a Zoom meeting.  ### Recurrence  `recurrence` takes one RRULE line with FREQ, INTERVAL, COUNT, UNTIL, BYDAY and BYSETPOS. Other parts are rejected with 400 (`param: recurrence`).  ### Reminders  Each `reminders.overrides` entry is `{ method, minutes }`, with `method` `popup` (default) or `email`.  - Google takes up to 5 overrides of either method. - Outlook keeps one popup reminder, the first override. An `email` override answers 400 `reminder_method_unsupported`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_calendar_event_request** | [**CreateCalendarEventRequest**](CreateCalendarEventRequest.md) |  | [required] |

### Return type

[**models::CreateCalendarEvent201Response**](createCalendarEvent_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_calendar_event

> models::DeleteEmailDraft200Response delete_calendar_event(event_id, account_id, calendar_id, notify_participants)
Delete an event

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** |  | [required] |
**account_id** | **String** | The connected Google, Microsoft or IMAP account. | [required] |
**calendar_id** | Option<**String**> | The calendar holding the event (an id from GET /v1/calendar/calendars). Defaults to the primary calendar. |  |
**notify_participants** | Option<**String**> | Who gets the cancellation email. Google only; `external` and `none` answer 400 on a Microsoft account. |  |[default to all]

### Return type

[**models::DeleteEmailDraft200Response**](deleteEmailDraft_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_calendar_event

> models::CreateCalendarEvent201Response get_calendar_event(event_id, account_id, calendar_id, timezone)
Get an event

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** |  | [required] |
**account_id** | **String** | The connected Google, Microsoft or IMAP account. | [required] |
**calendar_id** | Option<**String**> | The calendar holding the event (an id from GET /v1/calendar/calendars). Defaults to the primary calendar. |  |
**timezone** | Option<**String**> |  |  |

### Return type

[**models::CreateCalendarEvent201Response**](createCalendarEvent_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_calendar_event_instances

> models::ListCalendarEventInstances200Response list_calendar_event_instances(event_id, account_id, from, to, calendar_id, timezone, cursor, limit)
List the occurrences of a recurring event

Lists the occurrences and exceptions of a series between `from` and `to`. Each one has its own `id` to read, update or delete just that occurrence, and `originalStart` for its place in the pattern.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** | The series (master) event id. | [required] |
**account_id** | **String** |  | [required] |
**from** | **String** |  | [required] |
**to** | **String** |  | [required] |
**calendar_id** | Option<**String**> | The calendar holding the event (an id from GET /v1/calendar/calendars). Defaults to the primary calendar. |  |
**timezone** | Option<**String**> | IANA zone the `start` and `end` offsets are rendered in. |  |
**cursor** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |[default to 50]

### Return type

[**models::ListCalendarEventInstances200Response**](listCalendarEventInstances_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_calendar_events

> models::ListCalendarEvents200Response list_calendar_events(account_id, from, to, calendar_id, title, location, show_cancelled, expand_recurring, ical_uid, sort_order, cursor, limit, timezone)
List events in a window

Recurring series are expanded into their occurrences inside the window by default. `expandRecurring=false` lists the masters instead, including series that started before `from` and still recur in the window.  Events that overlap the window edges are included. `title` and `location` are substring matches applied to the fetched page.  When the provider does not answer, the last list read for the same account and query within the past six hours is returned with `stale: true`, `asOf` and an `X-Zernio-Stale-As-Of` header instead of a 502.  When there is no such list and the window is wider than 31 days, Zernio reads once more with the window cut to one day back and two weeks ahead of now (inside `from` and `to`). It returns that with `partial: true`, `coveredFrom`, `coveredTo` and a `pagination.nextCursor` for the rest.  Send the same request with that `cursor` until `nextCursor` is null. Each call returns a slice of up to 90 days, future first, then the past.  Slices are not sorted against each other, and an event on a slice edge can appear twice, so merge by `id`. The extra fields are absent on a normal read. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected Google, Microsoft or IMAP account. | [required] |
**from** | **String** |  | [required] |
**to** | **String** |  | [required] |
**calendar_id** | Option<**String**> | Defaults to the primary calendar. |  |
**title** | Option<**String**> |  |  |
**location** | Option<**String**> |  |  |
**show_cancelled** | Option<**bool**> |  |  |[default to false]
**expand_recurring** | Option<**bool**> |  |  |[default to true]
**ical_uid** | Option<**String**> |  |  |
**sort_order** | Option<**String**> | Order by start time across the whole window. On Google, `desc` reads the window in full, so a window over 2,500 events answers 400; narrow `from` and `to`. |  |[default to asc]
**cursor** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**timezone** | Option<**String**> | IANA zone the `start` and `end` offsets are rendered in. Default UTC. |  |

### Return type

[**models::ListCalendarEvents200Response**](listCalendarEvents_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_calendars

> models::ListCalendars200Response list_calendars(account_id)
List calendars

The account must have been connected with `scopes=calendar` (412 `account_scope_missing` otherwise).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected Google, Microsoft or IMAP account. | [required] |

### Return type

[**models::ListCalendars200Response**](listCalendars_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## rsvp_calendar_event

> models::CreateCalendarEvent201Response rsvp_calendar_event(event_id, rsvp_calendar_event_request)
Respond to an invitation

Accepts, declines or tentatively accepts on behalf of the mailbox and notifies the organizer, unless `sendResponse` is false.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** |  | [required] |
**rsvp_calendar_event_request** | [**RsvpCalendarEventRequest**](RsvpCalendarEventRequest.md) |  | [required] |

### Return type

[**models::CreateCalendarEvent201Response**](createCalendarEvent_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_calendar_event

> models::CreateCalendarEvent201Response update_calendar_event(event_id, update_calendar_event_request)
Update an event

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** |  | [required] |
**update_calendar_event_request** | [**UpdateCalendarEventRequest**](UpdateCalendarEventRequest.md) |  | [required] |

### Return type

[**models::CreateCalendarEvent201Response**](createCalendarEvent_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

