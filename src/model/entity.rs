#[derive(Clone)]
pub struct Entity {
    pub batch_id: String,
    pub time: String,
    pub value: String,
    pub result: String,
}
#[derive(Clone)]
pub struct ApiEntity {
    pub entity: Entity,
    pub router: String,
    pub detail_no: String,
    pub pay_time: String,
    pub fund_code: String,
    pub amount: String,
    pub info: String,
}
#[derive(Clone)]
pub struct KafkaEntity {
    pub entity: Entity,
    pub item_id: String,
    pub subject_code: String,
    pub event_type: String,
    pub tgh: String,
    pub sq_dvp_account: String,
    pub zz_dvp_account: String,
    pub tg_fee_account: String,
}
