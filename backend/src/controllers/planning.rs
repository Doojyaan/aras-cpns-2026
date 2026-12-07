use axum::{
    Json,
    extract::State,
    routing::{get, put},
};
use loco_rs::{app::AppContext, controller::Routes};

use crate::{
    error::ApiError,
    services::{
        auth::AuthUser,
        planning::{
            PlanningOverviewDto, UpdatePartnerConsentInput, UpdateStudyPlanInput,
            get_planning_overview, update_partner_consent, update_study_plan,
        },
    },
};

async fn overview(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
) -> Result<Json<PlanningOverviewDto>, ApiError> {
    Ok(Json(get_planning_overview(&ctx.db, &user.id).await?))
}

async fn save_study_plan(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Json(payload): Json<UpdateStudyPlanInput>,
) -> Result<Json<PlanningOverviewDto>, ApiError> {
    Ok(Json(update_study_plan(&ctx.db, &user.id, payload).await?))
}

async fn save_partner_consent(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Json(payload): Json<UpdatePartnerConsentInput>,
) -> Result<Json<PlanningOverviewDto>, ApiError> {
    Ok(Json(
        update_partner_consent(&ctx.db, &user.id, payload.share_progress).await?,
    ))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/planning")
        .add("/overview", get(overview))
        .add("/study-plan", put(save_study_plan))
        .add("/partner-consent", put(save_partner_consent))
}
