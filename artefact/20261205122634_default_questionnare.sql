WITH q AS (
    INSERT INTO questionnaire (name)
        VALUES ('Default onboarding form')
        RETURNING id
),

-- Question 1: Which Problem Areas (multiselect)
     q1 AS (
         INSERT INTO question (name, question_matter, question_meta_type, questionnaire_id)
             SELECT 'Which Problem Areas', 'What do you need help with?', 'multiselect', id FROM q
             RETURNING id
     ),
     q1_opts AS (
         INSERT INTO question_select_option (value, question_id)
             SELECT v, q1.id
             FROM q1, (VALUES
                           ('Separation Or Divorce'),
                           ('Lost Spark'),
                           ('Relationship Previous Trauma'),
                           ('Asperger''s Syndrome'),
                           ('ADHD/ADD'),
                           ('Abortion'),
                           ('Addiction (Experienced Yourself)'),
                           ('Addiction (Others)'),
                           ('Adoption'),
                           ('Aging'),
                           ('Anger'),
                           ('Anxiety'),
                           ('Arranged Marriages'),
                           ('Attachment Disorder'),
                           ('Autism'),
                           ('Body Image'),
                           ('Bullying'),
                           ('Cancer'),
                           ('Chem Sex'),
                           ('Childless Not By Choice'),
                           ('Climate'),
                           ('Co-Parenting'),
                           ('Cultural Problems'),
                           ('Death'),
                           ('Demanding Job'),
                           ('Dementia'),
                           ('Depression'),
                           ('Diabetes'),
                           ('Discrimination'),
                           ('Domestic Violence'),
                           ('Eating Disorder'),
                           ('Entrepreneurship'),
                           ('Erectile Dysfunction'),
                           ('Existential Crisis'),
                           ('Experience Of Being In A Cult'),
                           ('Exploration Of Childhood'),
                           ('Family'),
                           ('Family Estrangement'),
                           ('Fetischism'),
                           ('Gambling'),
                           ('Gaslighting'),
                           ('Gender Identity'),
                           ('Get Life Under Control'),
                           ('HIV/AIDS'),
                           ('Health Anxiety'),
                           ('Hoarding'),
                           ('Immigration And Integration'),
                           ('Infertility'),
                           ('Leadership'),
                           ('Lifestyle'),
                           ('Loneliness'),
                           ('Love Life'),
                           ('Made Redundant'),
                           ('Medical Trauma'),
                           ('Menopause'),
                           ('Mental Disability'),
                           ('Military'),
                           ('Money'),
                           ('Mood Swings'),
                           ('Narcissistic Personality Disorder (Experienced Yourself)'),
                           ('Narcissistic Personality Disorder (Others)'),
                           ('Negative Thoughts'),
                           ('Neurodevelopmental Disorders (NDs)'),
                           ('Obsessive-Compulsive Disorder (OCD)'),
                           ('PMS/PMDD'),
                           ('Panic Attacks'),
                           ('Paranoia'),
                           ('Parenthood'),
                           ('Passive Aggressive'),
                           ('Past Life Events'),
                           ('Performance Anxiety Or Perfectionism'),
                           ('Personal Development'),
                           ('Pet Loss'),
                           ('Phobias'),
                           ('Physical Disability'),
                           ('Polyamory'),
                           ('Post-Traumatic Stress Disorder (PTSD)'),
                           ('Pregnancy Or Post-Partum Depression'),
                           ('Psychedelic Integration'),
                           ('Racism'),
                           ('Relationship To Food'),
                           ('Relationships'),
                           ('Religion Or Spirituality'),
                           ('Retirement'),
                           ('Self-Esteem And Self-Confidence'),
                           ('Self-Harm'),
                           ('Separation Or Divorce'),
                           ('Serious Illness'),
                           ('Sexism'),
                           ('Sexual Difficulties'),
                           ('Sexual Trauma'),
                           ('Sexuality'),
                           ('Sleeping Difficulties'),
                           ('Smoking'),
                           ('Social Media'),
                           ('Sorrow Or Grief'),
                           ('Sport And Performance'),
                           ('Stress Or Burnout'),
                           ('Tourette''s Syndrome'),
                           ('Toxic Masculinity/Macho Culture'),
                           ('Trauma'),
                           ('Traumatic Childbirth'),
                           ('Unsure Of Having Children'),
                           ('War'),
                           ('Work'),
                           ('World Events'),
                           ('Other')
             ) AS opts(v)
             RETURNING question_id
     ),

-- Question 2: Which Skills (multiselect)
     q2 AS (
         INSERT INTO question (name, question_matter, question_meta_type, questionnaire_id)
             SELECT 'Which Skills', 'What do you want to work on or learn in therapy?', 'multiselect', id FROM q
             RETURNING id
     ),
     q2_opts AS (
         INSERT INTO question_select_option (value, question_id)
             SELECT v, q2.id
             FROM q2, (VALUES
                           ('Lost Spark'),
                           ('Relationship Previous Trauma'),
                           ('Acceptance'),
                           ('Address Childhood'),
                           ('Anger Management'),
                           ('Anxiety Management'),
                           ('Boundary Setting'),
                           ('Build Self-Esteem'),
                           ('Changing Thought Patterns'),
                           ('Communication'),
                           ('Conflict Management'),
                           ('Cultural Integration'),
                           ('Explore Core Cause Or Problem'),
                           ('Find Balance'),
                           ('Find Purpose And Meaning'),
                           ('Finding Meaningful Activity'),
                           ('Get Back To Work'),
                           ('Get In Touch With Feelings'),
                           ('Handle Discrimination'),
                           ('Handle Fluctuating Emotions'),
                           ('Handle Grief And Loss'),
                           ('Handle Negative Thoughts'),
                           ('Handle Racism'),
                           ('Identify My Needs And Feelings'),
                           ('Improving Relationships'),
                           ('Impulse Control'),
                           ('Intimacy'),
                           ('Managing Difficult Life Events'),
                           ('Mood Management'),
                           ('Overcome Fears'),
                           ('Problem Solving'),
                           ('Self-Love And Compassion'),
                           ('Self-Understanding'),
                           ('Stress Management'),
                           ('Structure And Planning'),
                           ('Trauma Healing'),
                           ('Work Out What You Want From Life'),
                           ('Other'),
                           ('I Don''t Know')
             ) AS opts(v)
             RETURNING question_id
     ),

-- Question 3: Patient Age (select)
     q3 AS (
         INSERT INTO question (name, question_matter, question_meta_type, questionnaire_id)
             SELECT 'Patient Age', 'How old are you?', 'select', id FROM q
             RETURNING id
     ),
     q3_opts AS (
         INSERT INTO question_select_option (value, question_id)
             SELECT v, q3.id
             FROM q3, (VALUES
                           ('Under 18'),
                           ('18-25'),
                           ('26-35'),
                           ('36-45'),
                           ('46-55'),
                           ('56-65'),
                           ('Over 65')
             ) AS opts(v)
             RETURNING question_id
     ),

-- Question 4: Over 16 Check (boolean, stored as 'text' placeholder — no options)
     q4 AS (
         INSERT INTO question (name, question_matter, question_meta_type, questionnaire_id)
             SELECT 'Over 16 Check', 'Are you at least 16 years old?', 'text', id FROM q
             RETURNING id
     ),

-- Question 5: Patient Gender (select)
     q5 AS (
         INSERT INTO question (name, question_matter, question_meta_type, questionnaire_id)
             SELECT 'Patient Gender', 'What gender do you identify as?', 'select', id FROM q
             RETURNING id
     ),
     q5_opts AS (
         INSERT INTO question_select_option (value, question_id)
             SELECT v, q5.id
             FROM q5, (VALUES
                           ('Woman'),
                           ('Man'),
                           ('Non-Binary')
             ) AS opts(v)
             RETURNING question_id
     )

SELECT q.id AS questionnaire_id FROM q;