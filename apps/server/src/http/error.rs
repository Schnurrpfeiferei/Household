//! Errors as the clients receive them: a status and an [`ApiError`] body.

use crate::protocol::{ApiError, ErrorCode};
use laravel::axum::Json;
use laravel::http::{IntoResponse, Response, StatusCode};

use crate::repositories::{InviteProblem, StoreError};
use crate::services::ServiceError;

/// A [`ServiceError`] as an HTTP response with an [`ApiError`] body.
pub struct ApiFailure(pub ServiceError);

impl From<ServiceError> for ApiFailure {
    fn from(error: ServiceError) -> Self {
        Self(error)
    }
}

pub fn error_response(status: StatusCode, code: ErrorCode, message: String) -> Response {
    (status, Json(ApiError { code, message })).into_response()
}

/// The status for a Hub's refusal passed on to the app: the Hub's own meaning
/// where the app can act on it, and a bad gateway for the rest.
fn refused_status(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::NotFound => StatusCode::NOT_FOUND,
        ErrorCode::BadRequest => StatusCode::BAD_REQUEST,
        ErrorCode::RateLimited | ErrorCode::DailyLimit => StatusCode::TOO_MANY_REQUESTS,
        ErrorCode::AlreadyClaimed | ErrorCode::NotEnoughMaterials => StatusCode::CONFLICT,
        ErrorCode::Implausible => StatusCode::UNPROCESSABLE_ENTITY,
        ErrorCode::InstanceBanned
        | ErrorCode::NotRanked
        | ErrorCode::NotFriends
        | ErrorCode::NotOptedIn
        | ErrorCode::DomainCheckFailed => StatusCode::FORBIDDEN,
        _ => StatusCode::BAD_GATEWAY,
    }
}

impl IntoResponse for ApiFailure {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            ServiceError::Unauthorized | ServiceError::InvalidCredentials => {
                StatusCode::UNAUTHORIZED
            }
            ServiceError::BadRequest
            | ServiceError::Store(StoreError::AdminProtected)
            | ServiceError::InvalidEmail
            | ServiceError::WeakPassword
            | ServiceError::InvalidHandle
            | ServiceError::InvalidName
            | ServiceError::NoteTooLong
            | ServiceError::InvalidContactName
            | ServiceError::InvalidContactEmail
            | ServiceError::InvalidContactPhone
            | ServiceError::ContactFieldTooLong
            | ServiceError::InvalidItemName
            | ServiceError::InvalidRecipe(_)
            | ServiceError::InvalidDocumentName
            | ServiceError::Store(StoreError::InvalidFolder)
            | ServiceError::InvalidPlanName
            | ServiceError::InvalidMealFields
            | ServiceError::InvalidMealRange
            | ServiceError::Store(
                StoreError::InvalidMeal | StoreError::EmptyRange | StoreError::MealPrep,
            )
            | ServiceError::InvalidExpenseFields
            | ServiceError::InvalidCategoryName
            | ServiceError::InvalidCurrency
            | ServiceError::InvalidSplit
            | ServiceError::InvalidReceipt
            | ServiceError::Store(StoreError::InvalidReceipt)
            | ServiceError::Store(StoreError::InvalidSaving)
            | ServiceError::Store(StoreError::InvalidExpense)
            | ServiceError::InvalidStapleName
            | ServiceError::InvalidShoppingName
            | ServiceError::InvalidShoppingAmount
            | ServiceError::InvalidShoppingShop
            | ServiceError::InvalidShoppingUnit
            | ServiceError::Store(StoreError::InvalidList)
            | ServiceError::InvalidWishTitle
            | ServiceError::WishFieldTooLong
            | ServiceError::InvalidWishLink
            | ServiceError::Store(StoreError::InvalidPerson)
            | ServiceError::ItemFieldTooLong
            | ServiceError::InvalidItemQuantity
            | ServiceError::NoteEmpty
            | ServiceError::NoteTextTooLong
            | ServiceError::InvalidDueDay
            | ServiceError::InvalidInterval
            | ServiceError::Store(StoreError::NotRecurring)
            | ServiceError::InvalidColor
            | ServiceError::InvalidBirthday
            | ServiceError::BirthdayInFuture
            | ServiceError::InvalidSetting
            | ServiceError::InvalidImportUrl
            | ServiceError::ImportTextTooLong
            | ServiceError::UnsupportedVideo
            | ServiceError::InvalidAi(_)
            | ServiceError::NotAnImage
            | ServiceError::EmptyMessage
            | ServiceError::MessageTooLong
            | ServiceError::DungeonLocked => StatusCode::BAD_REQUEST,
            ServiceError::StaleTurn | ServiceError::NotEnoughMaterials => StatusCode::CONFLICT,
            ServiceError::RegistrationClosed
            | ServiceError::Store(StoreError::RegistrationClosed) => StatusCode::FORBIDDEN,
            ServiceError::EmailTaken
            | ServiceError::Store(StoreError::EmailTaken | StoreError::HandleTaken) => {
                StatusCode::CONFLICT
            }
            ServiceError::SecretsKeyMissing => StatusCode::CONFLICT,
            ServiceError::InvalidSecretsKey => StatusCode::INTERNAL_SERVER_ERROR,
            ServiceError::PictureTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ServiceError::NotFound
            | ServiceError::Store(
                StoreError::NoSuchInvite
                | StoreError::NoSuchHousehold
                | StoreError::NoSuchMember
                | StoreError::NoSuchTask
                | StoreError::NoSuchContact
                | StoreError::NoSuchItem
                | StoreError::NoSuchRecipe
                | StoreError::NoSuchDocument
                | StoreError::NoSuchWishlist
                | StoreError::NoSuchShopping
                | StoreError::NoSuchPantry
                | StoreError::NoSuchMeal
                | StoreError::NoSuchMoney
                | StoreError::NoSuchChest
                | StoreError::NoSuchBattle
                | StoreError::NoSuchCreature
                | StoreError::NoSuchEquipment
                | StoreError::NoSuchBoost
                | StoreError::NoSuchImport
                | StoreError::NoSuchNote
                | StoreError::NoSuchEntry
                | StoreError::Invite(InviteProblem::Unknown),
            ) => StatusCode::NOT_FOUND,
            ServiceError::Store(StoreError::NotOwner | StoreError::NotUploader) => {
                StatusCode::FORBIDDEN
            }
            ServiceError::FileTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ServiceError::FileTypeNotAllowed => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            ServiceError::Store(StoreError::InvalidAssignee) => StatusCode::BAD_REQUEST,
            ServiceError::Store(StoreError::OwnerMustStay) => StatusCode::CONFLICT,
            ServiceError::Store(StoreError::Invite(_)) => StatusCode::GONE,
            ServiceError::RateLimited | ServiceError::DailyLimit => StatusCode::TOO_MANY_REQUESTS,
            ServiceError::HubUnavailable | ServiceError::AlreadyClaimed => StatusCode::CONFLICT,
            ServiceError::BadSignature => StatusCode::UNAUTHORIZED,
            ServiceError::InstanceBanned
            | ServiceError::NotRanked
            | ServiceError::NotOptedIn
            | ServiceError::NotFriends => StatusCode::FORBIDDEN,
            ServiceError::DomainCheckFailed => StatusCode::BAD_REQUEST,
            ServiceError::Implausible(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ServiceError::HubRefused { code, .. } => refused_status(*code),
            ServiceError::AiNotSetUp => StatusCode::CONFLICT,
            ServiceError::AiFailed => StatusCode::BAD_GATEWAY,
            ServiceError::Store(StoreError::UnknownChannel) => StatusCode::NOT_FOUND,
            ServiceError::Store(StoreError::Backend(_)) | ServiceError::Internal => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        let message = if status == StatusCode::INTERNAL_SERVER_ERROR {
            // Details go to the log, not to the client.
            tracing::error!(error = %self.0, "request failed");
            "internal error".to_owned()
        } else {
            self.0.to_string()
        };
        error_response(status, self.0.code(), message)
    }
}
