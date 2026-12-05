create type "OnboardingType" as enum ('Individual', 'Company');
create type "QuestionMetaType" as enum ('text', 'select', 'multiselect');
create table onboarding
(
    id          serial,
    "public_id" uuid             not null,
    "type"      "OnboardingType" not null default 'Individual'
);

create table questionnaire
(
    id     serial,
    "name" text not null
);

create table question
(
    id                   serial,
    name                 text not null,
    "question_matter"    text not null,
    "question_meta_type" "QuestionMetaType",
    "questionnaire_id"   int references questionnaire (id) on delete cascade
);

create table question_select_option
(
    id            serial,
    value         text not null,
    "question_id" int references question on delete cascade
);

create table answer
(
    id               serial not null,
    content          text default null,
    option_reference int  default null,
    "question_id"    int references question (id) on delete cascade,
    "questionare_id" int references questionnaire (id) on delete cascade
)

