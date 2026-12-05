create type "OnboardingType" as enum ('Individual', 'Company');
create type "OnboardingState" as enum ('Pending', 'Completed');
create type "QuestionMetaType" as enum ('text', 'select', 'multiselect');

create table questionnaire
(
    id     serial primary key,
    "name" text not null unique
);

create table onboarding
(
    id                 serial primary key,
    "public_id"        uuid              not null,
    "type"             "OnboardingType"  not null        default 'Individual',
    "state"            "OnboardingState" not null        default 'Pending',
    "questionnaire_id" int references questionnaire (id)
);



create table question
(
    id                   serial primary key,
    name                 text not null,
    "question_matter"    text not null,
    "question_meta_type" "QuestionMetaType",
    "questionnaire_id"   int references questionnaire (id) on delete cascade
);

create table question_select_option
(
    id            serial primary key,
    value         text not null,
    "question_id" int references question on delete cascade
);

create table answer
(
    id               serial primary key,
    content          text not null default '',
    option_reference int           default null,
    "question_id"    int references question (id) on delete cascade,
    "questionare_id" int references questionnaire (id) on delete cascade,
    "onboarding_id" int references onboarding (id) on delete cascade
);

