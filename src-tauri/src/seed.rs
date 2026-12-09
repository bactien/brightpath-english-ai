use crate::models::{AddVocabInput, LessonRecord, PlacementQuestion};
use serde_json::json;

pub fn default_lessons() -> Vec<LessonRecord> {
    vec![
        // ======================== CAP 1 (TIEU HOC, LOP 1-5) ========================
        LessonRecord {
            id: "c1-listen-1".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "My Happy Classroom & School Things".into(),
            title_vi: "Lớp học vui vẻ & Đồ dùng học tập".into(),
            cefr: "Pre-A1".into(),
            topic: "School".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Hello! My name is Lan. I have a blue school bag. Inside my bag, I have two pencils, one red ruler, and a new notebook. I love going to school every morning!",
                "translationVi": "Xin chào! Tên mình là Lan. Mình có một chiếc cặp sách màu xanh dương. Trong cặp mình có hai chiếc bút chì, một chiếc thước kẻ màu đỏ và một quyển vở mới. Mình thích đi học mỗi buổi sáng!",
                "recommendedSpeed": 0.8,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What color is Lan's school bag?",
                        "options": ["Red", "Blue", "Yellow", "Green"],
                        "correctIndex": 1,
                        "explanationVi": "Lan nói: 'I have a blue school bag' -> màu xanh dương (Blue)."
                    },
                    {
                        "type": "mcq",
                        "question": "How many pencils are inside her bag?",
                        "options": ["One pencil", "Two pencils", "Three pencils", "Four pencils"],
                        "correctIndex": 1,
                        "explanationVi": "Lan nói: 'I have two pencils' -> hai chiếc bút chì."
                    }
                ],
                "fillBlank": {
                    "sentence": "Inside my bag, I have two pencils, one red ______, and a new notebook.",
                    "answer": "ruler",
                    "hintVi": "Đồ dùng để kẻ thẳng (thước kẻ)"
                },
                "dictation": "I have a blue school bag."
            }),
        },
        LessonRecord {
            id: "c1-listen-2".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Cute Animals at the Zoo".into(),
            title_vi: "Các bạn thú dễ thương ở Sở thú".into(),
            cefr: "A1".into(),
            topic: "Animals".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Today we visit the sunny zoo! Look at the tall giraffe eating green leaves. Next to it, three playful monkeys are climbing the big tree. My little brother loves the baby elephant!",
                "translationVi": "Hôm nay chúng mình đi thăm sở thú đầy nắng! Hãy nhìn chú hươu cao cổ cao lớn đang ăn lá xanh kìa. Bên cạnh đó, ba chú khỉ tinh nghịch đang trèo cây to. Em trai mình thích nhất chú voi con!",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What is the giraffe eating?",
                        "options": ["Bananas", "Green leaves", "Apples", "Carrots"],
                        "correctIndex": 1,
                        "explanationVi": "Trong bài có câu 'the tall giraffe eating green leaves'."
                    },
                    {
                        "type": "mcq",
                        "question": "Which animal does the little brother love?",
                        "options": ["The monkey", "The lion", "The baby elephant", "The tiger"],
                        "correctIndex": 2,
                        "explanationVi": "Câu cuối nói: 'My little brother loves the baby elephant!'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Three playful ______ are climbing the big tree.",
                    "answer": "monkeys",
                    "hintVi": "Chú khỉ (số nhiều có 's')"
                },
                "dictation": "My little brother loves the baby elephant."
            }),
        },
        LessonRecord {
            id: "c1-speak-1".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Phonics & Greeting Friends".into(),
            title_vi: "Luyện phát âm & Chào hỏi bạn mới".into(),
            cefr: "Pre-A1".into(),
            topic: "Greetings".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Good morning! My name is Nam.",
                        "ipa": "/ɡʊd ˈmɔːrnɪŋ! maɪ neɪm ɪz næm/",
                        "meaningVi": "Chào buổi sáng! Tên mình là Nam.",
                        "focusTipVi": "Chú ý bật âm /d/ nhẹ ở cuối 'Good' và âm /z/ ở 'is'."
                    },
                    {
                        "text": "She likes apples, bananas, and oranges.",
                        "ipa": "/ʃiː laɪks ˈæpəlz, bəˈnɑːnəz, ænd ˈɒrɪndʒɪz/",
                        "meaningVi": "Bạn ấy thích táo, chuối và cam.",
                        "focusTipVi": "Rất quan trọng: nhớ bật âm gió /s/, /z/ ở cuối 'likes', 'apples', 'bananas', 'oranges'!"
                    },
                    {
                        "text": "Thank you very much! See you tomorrow.",
                        "ipa": "/θæŋk juː ˈveri mʌtʃ! siː juː təˈmɒroʊ/",
                        "meaningVi": "Cảm ơn bạn rất nhiều! Hẹn gặp lại ngày mai.",
                        "focusTipVi": "Âm 'th' (/θ/) trong 'Thank': đặt nhẹ đầu lưỡi giữa hai hàm răng và thổi hơi."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-1".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "A Picnic in the Park".into(),
            title_vi: "Chuyến dã ngoại trong công viên".into(),
            cefr: "A1".into(),
            topic: "Family & Weekend".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "On Sunday morning, Mia and her family go to the park. The sun is bright and the sky is blue. Mia brings a small kite and her brother brings a red ball. At noon, they sit under a big green tree. They eat fresh sandwiches and sweet apples together. Everyone feels very happy!",
                "translationVi": "Vào sáng Chủ Nhật, Mia và gia đình đi công viên. Mặt trời tỏa nắng rực rỡ và bầu trời xanh ngắt. Mia mang theo một chiếc diều nhỏ còn em trai bạn ấy mang một quả bóng đỏ. Đến trưa, cả nhà ngồi dưới một tán cây xanh lớn. Họ cùng nhau ăn bánh mì kẹp tươi ngon và những quả táo ngọt lịm. Ai cũng cảm thấy thật vui vẻ!",
                "glossary": {
                    "park": { "phonetic": "/pɑːrk/", "partOfSpeech": "noun", "meaningVi": "công viên", "explanationVi": "Nơi công cộng có nhiều cây xanh để đi dạo và vui chơi.", "exampleEn": "We walk in the park on Sunday.", "exampleVi": "Chúng tôi đi dạo trong công viên vào Chủ Nhật." },
                    "bright": { "phonetic": "/braɪt/", "partOfSpeech": "adjective", "meaningVi": "rực rỡ, sáng chói", "explanationVi": "Miêu tả ánh nắng hoặc màu sắc tươi sáng.", "exampleEn": "The sun is bright today.", "exampleVi": "Hôm nay mặt trời nắng rực rỡ." },
                    "kite": { "phonetic": "/kaɪt/", "partOfSpeech": "noun", "meaningVi": "con diều", "explanationVi": "Đồ chơi bay trên trời nhờ gió.", "exampleEn": "Mia loves flying a kite.", "exampleVi": "Mia thích thả diều." },
                    "together": { "phonetic": "/təˈɡeðər/", "partOfSpeech": "adverb", "meaningVi": "cùng nhau", "explanationVi": "Làm việc gì đó chung với người khác.", "exampleEn": "They eat lunch together.", "exampleVi": "Họ ăn trưa cùng nhau." },
                    "fresh": { "phonetic": "/freʃ/", "partOfSpeech": "adjective", "meaningVi": "tươi ngon, mới", "explanationVi": "Đồ ăn mới làm hoặc không khí trong lành.", "exampleEn": "I drink fresh milk every day.", "exampleVi": "Mình uống sữa tươi mỗi ngày." }
                },
                "questions": [
                    {
                        "question": "When do Mia and her family go to the park?",
                        "options": ["On Monday morning", "On Sunday morning", "On Friday evening", "On Saturday night"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu tiên viết: 'On Sunday morning, Mia and her family go to the park.'"
                    },
                    {
                        "question": "Where do they sit at noon?",
                        "options": ["On a boat", "Inside a car", "Under a big green tree", "In a restaurant"],
                        "correctIndex": 2,
                        "explanationVi": "Bài đọc nêu rõ: 'At noon, they sit under a big green tree.'"
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-write-1".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "Write About Your Pet or Favorite Animal".into(),
            title_vi: "Viết 3–4 câu về thú cưng hoặc con vật con thích".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Animals".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "promptEn": "Write 2 to 4 short sentences about your pet or favorite animal. Mention its name, color, and what it likes to eat or do.",
                "promptVi": "Con hãy viết 2 đến 4 câu ngắn về thú cưng hoặc con vật con yêu thích nhất (tên, màu sắc, món ăn hoặc trò chơi của nó).",
                "wordBank": ["cute", "fluffy", "white", "orange", "fish", "milk", "jump", "sleep", "play with me"],
                "starterTemplate": "I have a cute cat. Its name is Mimi. It is white and likes fish.",
                "minWords": 8,
                "maxWords": 45
            }),
        },
        LessonRecord {
            id: "c1-roleplay-1".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Buying Ice Cream at the Sweet Shop".into(),
            title_vi: "Mua kem ở tiệm bánh kẹo".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Daily Life".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Friendly Ice Cream Seller",
                "voiceRole": "kid_friendly",
                "openingEn": "Hello little friend! Welcome to Sunny Ice Cream Shop! What flavor do you want today: chocolate, strawberry, or vanilla?",
                "openingVi": "Xin chào bạn nhỏ! Chào mừng đến Tiệm Kem Nắng Mai! Hôm nay con muốn vị kem nào: sô-cô-la, dâu tây hay vani?",
                "goals": [
                    "Chào hỏi và chọn vị kem con thích",
                    "Chọn cốc hoặc ốc quế và hỏi giá tiền",
                    "Nói lời cảm ơn và tạm biệt lịch sự"
                ],
                "starterHints": [
                    { "en": "Hello! I want chocolate ice cream, please.", "vi": "Xin chào! Con muốn kem sô-cô-la ạ." },
                    { "en": "Can I have one strawberry ice cream?", "vi": "Cho con một cây kem dâu tây được không ạ?" }
                ]
            }),
        },
        LessonRecord {
            id: "c1-roleplay-2".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Making a New Friend at School".into(),
            title_vi: "Làm quen bạn mới ở lớp học".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "School Friends".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Tim (New Classmate)",
                "voiceRole": "kid_friendly",
                "openingEn": "Hi! Today is my first day in this class. What is your name?",
                "openingVi": "Chào bạn! Hôm nay là ngày đầu tiên mình học ở lớp này. Bạn tên là gì thế?",
                "goals": [
                    "Giới thiệu tên của con bằng tiếng Anh",
                    "Chia sẻ môn học hoặc trò chơi con yêu thích",
                    "Hẹn cùng chơi hoặc chào tạm biệt bạn"
                ],
                "starterHints": [
                    { "en": "Hello! My name is An. Nice to meet you!", "vi": "Chào bạn! Mình tên là An. Rất vui được gặp bạn!" },
                    { "en": "Hi Tim! I am in class 4A.", "vi": "Chào Tim! Mình học lớp 4A." }
                ]
            }),
        },
        LessonRecord {
            id: "c1-roleplay-3".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Visiting the Pet Clinic".into(),
            title_vi: "Đưa thú cưng đi khám bác sĩ".into(),
            cefr: "A1".into(),
            topic: "Animals & Care".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Kind Pet Doctor",
                "voiceRole": "kid_friendly",
                "openingEn": "Welcome to Happy Pet Clinic! Who did you bring today—a puppy, a kitty, or a bunny?",
                "openingVi": "Chào mừng đến Phòng khám Thú cưng Vui vẻ! Hôm nay con đưa bạn nhỏ nào tới khám—cún con, mèo con hay thỏ con?",
                "goals": [
                    "Nói tên hoặc loại thú cưng của con",
                    "Kể thói quen hoặc tình trạng của thú cưng",
                    "Cảm ơn bác sĩ và chào tạm biệt"
                ],
                "starterHints": [
                    { "en": "I brought my little puppy. He is cute!", "vi": "Con đưa chú cún nhỏ tới ạ. Bạn ấy dễ thương lắm!" },
                    { "en": "My cat looks tired today.", "vi": "Hôm nay mèo của con trông hơi mệt ạ." }
                ]
            }),
        },
        LessonRecord {
            id: "c1-roleplay-4".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Ordering Lunch at the School Canteen".into(),
            title_vi: "Gọi bữa trưa ở căng-tin trường".into(),
            cefr: "A1".into(),
            topic: "Food & Drinks".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Smiling Canteen Auntie",
                "voiceRole": "kid_friendly",
                "openingEn": "Good noon! You look hungry after class! Are you ready to order your lunch?",
                "openingVi": "Chào buổi trưa! Chắc con đói rồi đúng không? Con đã sẵn sàng gọi bữa trưa chưa?",
                "goals": [
                    "Gọi món ăn chính hoặc đồ uống con thích",
                    "Chọn hoa quả tráng miệng",
                    "Nói cảm ơn lịch sự khi nhận khay cơm"
                ],
                "starterHints": [
                    { "en": "Yes, please! What do we have today?", "vi": "Dạ sẵn sàng rồi ạ! Hôm nay có món gì ạ?" },
                    { "en": "I would like rice with chicken, please.", "vi": "Con muốn ăn cơm gà ạ." }
                ]
            }),
        },

        // ======================== CAP 2 (THCS, LOP 6-9) ========================
        LessonRecord {
            id: "c2-listen-1".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Joining the School Green Club".into(),
            title_vi: "Tham gia Câu lạc bộ Xanh ở trường".into(),
            cefr: "A2".into(),
            topic: "Environment & School".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "script": "Hi everyone! Our school Green Club meets every Wednesday afternoon at 4 PM in Room 204. Last month, students collected more than three hundred plastic bottles and planted twenty young trees around the playground. This week, we are going to design posters about saving electricity and water.",
                "translationVi": "Chào mọi người! Câu lạc bộ Xanh của trường mình họp vào mỗi chiều thứ Tư lúc 4 giờ chiều tại phòng 204. Tháng trước, các bạn học sinh đã thu gom hơn 300 chai nhựa và trồng 20 cây non quanh sân chơi. Tuần này, chúng mình sẽ thiết kế áp phích về tiết kiệm điện và nước.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "When does the Green Club meet?",
                        "options": ["Monday morning", "Wednesday afternoon", "Friday afternoon", "Saturday morning"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nói: 'meets every Wednesday afternoon at 4 PM'."
                    },
                    {
                        "type": "mcq",
                        "question": "What did students plant last month?",
                        "options": ["20 flowers", "300 bottles", "20 young trees", "12 posters"],
                        "correctIndex": 2,
                        "explanationVi": "Đoạn ghi âm nhắc đến: 'planted twenty young trees around the playground'."
                    }
                ],
                "fillBlank": {
                    "sentence": "This week, we are going to design ______ about saving electricity and water.",
                    "answer": "posters",
                    "hintVi": "Áp phích tuyên truyền (số nhiều)"
                },
                "dictation": "Students collected more than three hundred plastic bottles."
            }),
        },
        LessonRecord {
            id: "c2-listen-2".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Asking for Directions to the Museum".into(),
            title_vi: "Hỏi đường đến Bảo tàng Lịch sử".into(),
            cefr: "A2 / B1".into(),
            topic: "Travel & City".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "script": "Excuse me, could you tell me how to get to the History Museum? Sure! Walk straight down Nguyen Hue Street for about five minutes. When you see the central post office on your left, turn right at the traffic lights. The museum is right opposite the city library.",
                "translationVi": "Xin lỗi, bạn có thể chỉ cho mình đường đến Bảo tàng Lịch sử không? Chắc chắn rồi! Bạn đi thẳng theo đường Nguyễn Huệ khoảng 5 phút. Khi thấy bưu điện trung tâm ở bên tay trái, hãy rẽ phải tại đèn giao thông. Bảo tàng nằm ngay đối diện thư viện thành phố.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "Where should the visitor turn right?",
                        "options": ["At the museum gate", "At the traffic lights", "Next to the library", "Before Nguyen Hue Street"],
                        "correctIndex": 1,
                        "explanationVi": "Hướng dẫn nói rõ: 'turn right at the traffic lights'."
                    },
                    {
                        "type": "mcq",
                        "question": "What building is opposite the museum?",
                        "options": ["The post office", "The central park", "The city library", "The bus station"],
                        "correctIndex": 2,
                        "explanationVi": "Câu cuối: 'The museum is right opposite the city library.'"
                    }
                ],
                "fillBlank": {
                    "sentence": "The museum is right ______ the city library.",
                    "answer": "opposite",
                    "hintVi": "Giới từ chỉ vị trí 'đối diện'"
                },
                "dictation": "Walk straight down the street for about five minutes."
            }),
        },
        LessonRecord {
            id: "c2-speak-1".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Natural Conversation & Past Tense Endings".into(),
            title_vi: "Luyện phản xạ giao tiếp & Âm đuôi quá khứ -ed".into(),
            cefr: "A2 / B1".into(),
            topic: "Weekend & Hobbies".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Last weekend, I visited my grandparents and helped them water the garden.",
                        "ipa": "/lɑːst ˌwiːkˈend, aɪ ˈvɪzɪtɪd maɪ ˈɡrænperənts ænd helpt ðem ˈwɔːtər ðə ˈɡɑːrdn/",
                        "meaningVi": "Cuối tuần trước mình đã thăm ông bà và giúp ông bà tưới vườn.",
                        "focusTipVi": "Phân biệt 'visited' (/ɪd/) và 'helped' (/t/). Không đọc thành 'hép-tờ'!"
                    },
                    {
                        "text": "Although it rained heavily, our team finished the science project on time.",
                        "ipa": "/ɔːlˈðoʊ ɪt reɪnd ˈhevɪli, ˈaʊər tiːm ˈfɪnɪʃt ðə ˈsaɪəns ˈprɒdʒekt ɒn taɪm/",
                        "meaningVi": "Mặc dù trời mưa to, nhóm mình vẫn hoàn thành dự án khoa học đúng hạn.",
                        "focusTipVi": "Chú ý trọng âm 'al-THOUGH' và âm /ʃt/ ở cuối 'finished'."
                    },
                    {
                        "text": "Would you like to join our English speaking club this Thursday?",
                        "ipa": "/wʊd juː laɪk tuː dʒɔɪn ˈaʊər ˈɪŋɡlɪʃ ˈspiːkɪŋ klʌb ðɪs ˈθɜːrzdeɪ/",
                        "meaningVi": "Bạn có muốn tham gia câu lạc bộ nói tiếng Anh vào thứ Năm này không?",
                        "focusTipVi": "Lên giọng nhẹ ở cuối câu hỏi Yes/No và nối âm 'Would_you'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-1".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "How Teens Can Balance Screen Time and Study".into(),
            title_vi: "Cân bằng thời gian dùng thiết bị điện tử và học tập".into(),
            cefr: "A2 / B1".into(),
            topic: "Technology & Health".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "Smartphones and tablets make studying much faster because students can look up new words and watch science videos anytime. However, spending too many hours staring at a bright screen can cause tired eyes and poor sleep. Many teachers suggest the 20-20-20 rule: every twenty minutes, look at something twenty feet away for twenty seconds. Turning off notifications during homework also helps teenagers focus better and finish tasks earlier.",
                "translationVi": "Điện thoại thông minh và máy tính bảng giúp việc học nhanh hơn nhiều vì học sinh có thể tra từ mới và xem video khoa học bất cứ lúc nào. Tuy nhiên, dành quá nhiều giờ nhìn chằm chằm vào màn hình sáng có thể gây mỏi mắt và ngủ không ngon giấc. Nhiều giáo viên gợi ý quy tắc 20-20-20: cứ mỗi 20 phút, hãy nhìn một vật cách xa 20 feet trong 20 giây. Tắt thông báo khi làm bài tập cũng giúp học sinh tập trung tốt hơn và hoàn thành bài sớm hơn.",
                "glossary": {
                    "notifications": { "phonetic": "/ˌnoʊtɪfɪˈkeɪʃənz/", "partOfSpeech": "noun", "meaningVi": "thông báo (trên điện thoại/máy tính)", "explanationVi": "Tin nhắn hoặc cảnh báo bật lên từ các ứng dụng.", "exampleEn": "Turn off notifications while studying.", "exampleVi": "Hãy tắt thông báo khi đang học bài." },
                    "balance": { "phonetic": "/ˈbæləns/", "partOfSpeech": "verb/noun", "meaningVi": "cân bằng", "explanationVi": "Giữ sự hài hòa giữa hai hoạt động khác nhau.", "exampleEn": "Students should balance study and rest.", "exampleVi": "Học sinh nên cân bằng giữa học tập và nghỉ ngơi." },
                    "focus": { "phonetic": "/ˈfoʊkəs/", "partOfSpeech": "verb", "meaningVi": "tập trung", "explanationVi": "Dồn toàn bộ sự chú ý vào một việc.", "exampleEn": "Quiet music helps me focus.", "exampleVi": "Nhạc nhẹ giúp mình tập trung." },
                    "suggest": { "phonetic": "/səˈdʒest/", "partOfSpeech": "verb", "meaningVi": "gợi ý, đề xuất", "explanationVi": "Đưa ra một lời khuyên hoặc ý tưởng để cân nhắc.", "exampleEn": "My teacher suggests reading daily.", "exampleVi": "Cô giáo gợi ý nên đọc sách mỗi ngày." }
                },
                "questions": [
                    {
                        "question": "Why are smartphones helpful for studying?",
                        "options": ["They replace all teachers", "Students can look up words and watch science videos", "They cure tired eyes", "They give free snacks"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu đoạn văn giải thích: 'students can look up new words and watch science videos anytime'."
                    },
                    {
                        "question": "What does turning off notifications during homework do?",
                        "options": ["It breaks the tablet", "It helps teenagers focus better", "It makes homework longer", "It changes screen brightness"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối nêu: 'Turning off notifications during homework also helps teenagers focus better and finish tasks earlier.'"
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-write-1".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "A Healthy Habit You Practice Every Week".into(),
            title_vi: "Viết đoạn văn (60–100 từ) về một thói quen tốt hàng tuần".into(),
            cefr: "A2 / B1".into(),
            topic: "Lifestyle".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "promptEn": "Write a paragraph (60–100 words) about a healthy habit you practice every week (such as cycling, reading before bed, or cooking with family). Explain when you do it and why it benefits you.",
                "promptVi": "Viết một đoạn văn ngắn (60–100 từ) kể về một thói quen lành mạnh em duy trì mỗi tuần, thời gian thực hiện và lợi ích của thói quen đó.",
                "wordBank": ["moreover", "refreshing", "energetic", "habit", "in addition", "reduce stress", "beneficial"],
                "starterTemplate": "One healthy habit I practice every week is cycling around the lake on Saturday mornings. It keeps me energetic and helps me reduce stress after busy school days.",
                "minWords": 40,
                "maxWords": 130
            }),
        },
        LessonRecord {
            id: "c2-roleplay-1".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Planning a Science Project with a Classmate".into(),
            title_vi: "Thảo luận nhóm làm dự án Khoa học".into(),
            cefr: "A2 / B1".into(),
            topic: "School Collaboration".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Helpful Classmate (Alex)",
                "voiceRole": "teacher",
                "openingEn": "Hey! Our science teacher asked us to pick a project topic by Friday. Do you want to build a solar oven or test water filters?",
                "openingVi": "Này bạn! Thầy Khoa học yêu cầu nhóm mình chọn đề tài trước thứ Sáu đấy. Bạn muốn làm bếp năng lượng mặt trời hay thử nghiệm bộ lọc nước?",
                "goals": [
                    "Chọn đề tài dự án và nêu lý do",
                    "Phân công nhiệm vụ hoặc chuẩn bị vật liệu",
                    "Thống nhất lịch tập thuyết trình và cảm ơn"
                ],
                "starterHints": [
                    { "en": "I think testing water filters is super useful and practical.", "vi": "Mình thấy thử nghiệm bộ lọc nước rất hữu ích và thực tế." },
                    { "en": "Let's build a solar oven because it shows clean energy!", "vi": "Làm bếp năng lượng mặt trời đi vì nó thể hiện năng lượng sạch!" }
                ]
            }),
        },
        LessonRecord {
            id: "c2-roleplay-2".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Asking Directions & Buying Museum Tickets".into(),
            title_vi: "Hỏi đường và mua vé tham quan Bảo tàng".into(),
            cefr: "A2".into(),
            topic: "City & Travel".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Museum Information Staff",
                "voiceRole": "teacher",
                "openingEn": "Hello! Welcome to the City History Museum desk. Are you looking for directions to an exhibition hall or buying tickets?",
                "openingVi": "Xin chào! Chào mừng tới quầy thông tin Bảo tàng Lịch sử. Bạn đang tìm đường đến phòng trưng bày hay muốn mua vé?",
                "goals": [
                    "Hỏi đường hoặc loại vé học sinh",
                    "Hỏi giá vé và giờ mở/đóng cửa",
                    "Cảm ơn nhân viên hỗ trợ"
                ],
                "starterHints": [
                    { "en": "Excuse me, could you tell me the way to the dinosaur hall?", "vi": "Xin lỗi, bạn chỉ cho mình đường tới khu khủng long được không?" },
                    { "en": "I'd like to buy a student ticket, please.", "vi": "Mình muốn mua một vé học sinh ạ." }
                ]
            }),
        },
        LessonRecord {
            id: "c2-roleplay-3".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Dining Out & Ordering for the Family".into(),
            title_vi: "Đặt bàn và gọi món cho gia đình ở nhà hàng".into(),
            cefr: "A2 / B1".into(),
            topic: "Food & Hospitality".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Polite Restaurant Waiter",
                "voiceRole": "teacher",
                "openingEn": "Good evening! Welcome to Lotus Garden Restaurant. How many people are in your family tonight?",
                "openingVi": "Chào buổi tối! Chào mừng đến Nhà hàng Vườn Sen. Tối nay gia đình mình có mấy người ạ?",
                "goals": [
                    "Yêu cầu bàn cho gia đình và gọi đồ uống",
                    "Gọi món chính và lưu ý khẩu vị/dị ứng",
                    "Nói lời cảm ơn lịch sự"
                ],
                "starterHints": [
                    { "en": "Good evening! A table for four people, please.", "vi": "Chào buổi tối! Cho gia đình mình bàn 4 người nhé." },
                    { "en": "Could we sit near the window, please?", "vi": "Chúng tôi ngồi gần cửa sổ được không ạ?" }
                ]
            }),
        },
        LessonRecord {
            id: "c2-roleplay-4".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "International Summer Camp Cultural Exchange".into(),
            title_vi: "Giao lưu văn hóa với bạn quốc tế tại trại hè".into(),
            cefr: "B1".into(),
            topic: "Culture & Hobbies".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Maya (Student from Singapore)",
                "voiceRole": "teacher",
                "openingEn": "Hi! I'm Maya from Singapore, and this is my first time joining the Asian Youth Camp. Where in Vietnam are you from?",
                "openingVi": "Chào bạn! Mình là Maya từ Singapore, đây là lần đầu mình tham gia Trại hè Thanh niên Châu Á. Bạn đến từ tỉnh/thành nào ở Việt Nam thế?",
                "goals": [
                    "Giới thiệu quê hương và một món ăn/lễ hội Việt Nam",
                    "Trao đổi về sở thích học tiếng Anh",
                    "Chào tạm biệt và giữ liên lạc"
                ],
                "starterHints": [
                    { "en": "Hi Maya! I'm from Hanoi, Vietnam. Nice to meet you!", "vi": "Chào Maya! Mình đến từ Hà Nội, Việt Nam. Rất vui được gặp bạn!" },
                    { "en": "I live in Ho Chi Minh City, which is super lively!", "vi": "Mình sống ở TP. Hồ Chí Minh, nơi rất sôi động!" }
                ]
            }),
        },

        // ======================== CAP 3 (THPT, LOP 10-12) ========================
        LessonRecord {
            id: "c3-listen-1".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Artificial Intelligence and Future Careers".into(),
            title_vi: "Trí tuệ nhân tạo và Nghề nghiệp tương lai".into(),
            cefr: "B1 / B2".into(),
            topic: "Technology & Career".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "While automation is transforming routine administrative tasks, economists emphasize that uniquely human capabilities—such as empathy, ethical judgment, and cross-disciplinary creativity—remain irreplaceable. Consequently, high school students are encouraged to cultivate lifelong learning habits rather than memorizing static facts.",
                "translationVi": "Trong khi tự động hóa đang chuyển đổi các công việc hành chính lặp lại, các nhà kinh tế nhấn mạnh rằng những năng lực đặc thù của con người—như sự thấu cảm, phán đoán đạo đức và sáng tạo liên ngành—vẫn không thể thay thế. Do đó, học sinh trung học được khuyến khích rèn luyện thói quen học tập suốt đời thay vì học vẹt kiến thức tĩnh.",
                "recommendedSpeed": 1.05,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "According to economists, which skills remain irreplaceable?",
                        "options": ["Fast typing and filing", "Empathy, ethical judgment, and creativity", "Memorizing historical dates", "Repeating routine calculations"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nêu rõ: 'uniquely human capabilities—such as empathy, ethical judgment, and cross-disciplinary creativity—remain irreplaceable'."
                    },
                    {
                        "type": "mcq",
                        "question": "What are high school students advised to cultivate?",
                        "options": ["Static memorization", "Lifelong learning habits", "Administrative routines", "Working alone without tools"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối khuyên: 'encouraged to cultivate lifelong learning habits'."
                    }
                ],
                "fillBlank": {
                    "sentence": "High school students are encouraged to ______ lifelong learning habits.",
                    "answer": "cultivate",
                    "hintVi": "Động từ học thuật mang nghĩa 'trau dồi, nuôi dưỡng'"
                },
                "dictation": "Automation is transforming routine administrative tasks rapidly."
            }),
        },
        LessonRecord {
            id: "c3-listen-2".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Urban Green Spaces & Mental Well-being".into(),
            title_vi: "Không gian xanh đô thị & Sức khỏe tinh thần".into(),
            cefr: "B2".into(),
            topic: "Environment & Society".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "Recent longitudinal studies reveal that residents living within a ten-minute walk of public greenery experience measurably lower cortisol levels. Urban planners now integrate pocket parks and vertical gardens into dense neighborhoods to mitigate heat islands and foster community cohesion.",
                "translationVi": "Các nghiên cứu dài hạn gần đây cho thấy cư dân sống trong bán kính đi bộ 10 phút tới mảng xanh công cộng có mức hormone căng thẳng cortisol thấp hơn rõ rệt. Các nhà quy hoạch đô thị hiện tích hợp công viên bỏ túi và vườn thẳng đứng vào khu dân cư đông đúc để giảm đảo nhiệt và gắn kết cộng đồng.",
                "recommendedSpeed": 1.05,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What benefit do residents near public greenery experience?",
                        "options": ["Higher traffic speed", "Measurably lower cortisol levels", "Larger apartments", "Lower electricity taxes"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe chỉ ra: 'experience measurably lower cortisol levels'."
                    },
                    {
                        "type": "mcq",
                        "question": "Why do urban planners build vertical gardens?",
                        "options": ["To mitigate heat islands and foster cohesion", "To replace public schools", "To expand parking lots", "To increase building height"],
                        "correctIndex": 0,
                        "explanationVi": "Mục đích được nêu là 'to mitigate heat islands and foster community cohesion'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Urban planners integrate vertical gardens to ______ heat islands.",
                    "answer": "mitigate",
                    "hintVi": "Động từ mang nghĩa 'giảm nhẹ, làm dịu bớt'"
                },
                "dictation": "Public greenery helps mitigate urban heat islands effectively."
            }),
        },
        LessonRecord {
            id: "c3-speak-1".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Academic Fluency & Natural Linking".into(),
            title_vi: "Luyện nói học thuật, trọng âm & nối âm tự nhiên".into(),
            cefr: "B1 / B2".into(),
            topic: "Academic Presentation".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "From my perspective, bilingual education broadens students' cultural horizons significantly.",
                        "ipa": "/frʌm maɪ pərˈspektɪv, baɪˈlɪŋɡwəl ˌedʒuˈkeɪʃən ˈbrɔːdnz ˈstjuːdənts ˈkʌltʃərəl həˈraɪzənz sɪɡˈnɪfɪkəntli/",
                        "meaningVi": "Theo quan điểm của tôi, giáo dục song ngữ mở rộng đáng kể tầm nhìn văn hóa cho học sinh.",
                        "focusTipVi": "Nhấn trọng âm chính ở 'per-SPEC-tive', 'bi-LIN-gual' và 'sig-NIF-i-cant-ly'. Bật âm /z/ ở 'broadens' và 'horizons'."
                    },
                    {
                        "text": "Although renewable energy requires substantial initial investment, its long-term environmental benefits are undeniable.",
                        "ipa": "/ɔːlˈðoʊ rɪˈnjuːəbəl ˈenərdʒi rɪˈkwaɪərz səbˈstænʃəl ɪˈnɪʃəl ɪnˈvestmənt.../",
                        "meaningVi": "Mặc dù năng lượng tái tạo đòi hỏi vốn đầu tư ban đầu lớn, lợi ích môi trường lâu dài là không thể phủ nhận.",
                        "focusTipVi": "Ngắt nhịp tự nhiên sau mệnh đề 'investment,' và giữ hơi chắc cho cụm 'long-term environmental benefits'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-1".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "The Paradox of Choice in the Digital Era".into(),
            title_vi: "Nghịch lý của sự lựa chọn trong kỷ nguyên số".into(),
            cefr: "B2".into(),
            topic: "Psychology & Society".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "At first glance, having virtually limitless options—from university majors to online courses—appears unambiguously empowering. Yet psychologist Barry Schwartz argues that excessive choice often triggers decision paralysis and post-decision regret. When individuals spend disproportionate energy comparing minor trade-offs, their overall satisfaction diminishes. Consequently, cultivating clear personal criteria before evaluating alternatives enables young adults to make confident, sustainable commitments without succumbing to chronic anxiety.",
                "translationVi": "Thoạt nhìn, việc có vô số lựa chọn gần như không giới hạn—từ ngành học đại học đến các khóa học trực tuyến—có vẻ hoàn toàn trao quyền cho con người. Tuy nhiên, nhà tâm lý học Barry Schwartz lập luận rằng quá nhiều lựa chọn thường gây ra sự tê liệt quyết định và cảm giác hối tiếc sau khi chọn. Khi cá nhân tiêu tốn quá nhiều năng lượng so sánh những đánh đổi nhỏ nhặt, mức độ hài lòng chung lại giảm sút. Do đó, việc xây dựng tiêu chí cá nhân rõ ràng trước khi đánh giá các phương án giúp người trẻ đưa ra cam kết tự tin và bền vững mà không rơi vào lo âu kéo dài.",
                "glossary": {
                    "excessive": { "phonetic": "/ɪkˈsesɪv/", "partOfSpeech": "adjective", "meaningVi": "quá mức, thái quá", "explanationVi": "Nhiều hơn mức cần thiết hoặc hợp lý.", "exampleEn": "Excessive screen use harms concentration.", "exampleVi": "Dùng màn hình quá mức làm giảm tập trung." },
                    "paralysis": { "phonetic": "/pəˈræləsɪs/", "partOfSpeech": "noun", "meaningVi": "sự tê liệt, đình trệ", "explanationVi": "Trong cụm 'decision paralysis': trạng thái phân vân đến mức không thể ra quyết định.", "exampleEn": "Too many menus caused decision paralysis.", "exampleVi": "Quá nhiều thực đơn khiến tôi phân vân không chọn được." },
                    "criteria": { "phonetic": "/kraɪˈtɪriə/", "partOfSpeech": "noun (plural)", "meaningVi": "các tiêu chí", "explanationVi": "Chuẩn mực dùng để đánh giá hoặc lựa chọn (số ít là criterion).", "exampleEn": "Define clear criteria before choosing a major.", "exampleVi": "Hãy xác định tiêu chí rõ ràng trước khi chọn ngành." },
                    "sustainable": { "phonetic": "/səˈsteɪnəbəl/", "partOfSpeech": "adjective", "meaningVi": "bền vững, lâu dài", "explanationVi": "Có thể duy trì ổn định trong thời gian dài.", "exampleEn": "Build a sustainable study routine.", "exampleVi": "Hãy xây dựng thói quen học tập bền vững." }
                },
                "questions": [
                    {
                        "question": "According to Barry Schwartz, what can excessive choice lead to?",
                        "options": ["Immediate happiness", "Decision paralysis and regret", "Elimination of personal criteria", "Higher academic grades"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc nêu trực tiếp: 'excessive choice often triggers decision paralysis and post-decision regret'."
                    },
                    {
                        "question": "What helps young adults make confident commitments?",
                        "options": ["Comparing every minor trade-off", "Avoiding all online courses", "Cultivating clear personal criteria beforehand", "Ignoring university options"],
                        "correctIndex": 2,
                        "explanationVi": "Câu cuối khẳng định: 'cultivating clear personal criteria before evaluating alternatives enables young adults to make confident, sustainable commitments'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-write-1".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Should High Schools Integrate AI Tutors Into Daily Study?".into(),
            title_vi: "Viết bài luận ngắn (140–220 từ): Có nên dùng Gia sư AI tại trường THPT?".into(),
            cefr: "B1 / B2".into(),
            topic: "Education & AI".into(),
            duration_minutes: 15,
            is_custom: false,
            content: json!({
                "promptEn": "Write an argumentative paragraph or short essay (140–220 words) discussing whether high schools should integrate AI tutors into students' daily learning. State a clear thesis, provide two supporting arguments with examples, and address one potential challenge.",
                "promptVi": "Viết bài luận ngắn (140–220 từ) bàn luận việc tích hợp Gia sư AI vào học tập hằng ngày ở bậc THPT. Nêu luận điểm rõ ràng, 2 lập luận có ví dụ và đề cập 1 thách thức cần khắc phục.",
                "wordBank": ["personalized feedback", "critical thinking", "over-reliance", "nevertheless", "complement", "foster autonomy"],
                "starterTemplate": "Integrating AI tutors into high school education offers undeniable advantages when guided responsibly. First, AI tools provide personalized feedback on writing and pronunciation...",
                "minWords": 90,
                "maxWords": 280
            }),
        },
        LessonRecord {
            id: "c3-roleplay-1".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "University Scholarship & Leadership Interview".into(),
            title_vi: "Phỏng vấn học bổng Đại học bằng tiếng Anh".into(),
            cefr: "B2".into(),
            topic: "Academic & Career".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "University Admissions Officer",
                "voiceRole": "academic",
                "openingEn": "Good afternoon! Thank you for applying to our Global Youth Scholarship. To begin, could you share a challenge you overcame in high school and what it taught you about leadership?",
                "openingVi": "Chào buổi chiều! Cảm ơn bạn đã ứng tuyển Học bổng Tài năng Trẻ Toàn cầu. Để bắt đầu, bạn có thể chia sẻ một thử thách mình từng vượt qua ở bậc THPT và bài học lãnh đạo rút ra từ đó không?",
                "goals": [
                    "Chia sẻ một thử thách thực tế và bài học lãnh đạo",
                    "Giải thích lý do chọn ngành học và mục tiêu dài hạn",
                    "Đề xuất sáng kiến cộng đồng & đặt câu hỏi kết thúc"
                ],
                "starterHints": [
                    { "en": "During grade 11, I coordinated a bilingual charity fair despite tight deadlines.", "vi": "Năm lớp 11, em đã điều phối hội chợ thiện nguyện song ngữ dù thời gian rất gấp." },
                    { "en": "Overcoming stage fright during our English debate competition taught me resilience.", "vi": "Vượt qua nỗi sợ sân khấu ở cuộc thi tranh biện tiếng Anh giúp em rèn sự kiên cường." }
                ]
            }),
        },
        LessonRecord {
            id: "c3-roleplay-2".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "Academic Debate: AI and Critical Thinking".into(),
            title_vi: "Tranh biện học thuật: AI và Tư duy phản biện".into(),
            cefr: "B2".into(),
            topic: "Technology & Ethics".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "Debate Panel Moderator",
                "voiceRole": "academic",
                "openingEn": "Welcome to today's High School Seminar! Our motion is: 'AI tutors enhance rather than undermine students' independent learning.' What is your opening stance?",
                "openingVi": "Chào mừng đến Hội thảo THPT hôm nay! Chủ đề tranh biện là: 'Gia sư AI nâng cao thay vì làm suy yếu khả năng tự học của học sinh.' Quan điểm mở đầu của bạn là gì?",
                "goals": [
                    "Nêu rõ lập trường đồng ý hoặc phản đối có luận điểm",
                    "Phản biện lại rủi ro lệ thuộc công nghệ",
                    "Đề xuất giải pháp/quy định lớp học thực tế"
                ],
                "starterHints": [
                    { "en": "From my perspective, AI tutors enhance learning when students verify reasoning independently.", "vi": "Theo góc nhìn của tôi, gia sư AI nâng cao việc học khi học sinh tự kiểm chứng lập luận." },
                    { "en": "I partially agree, provided schools set clear guidelines to prevent passive copying.", "vi": "Tôi đồng ý một phần, với điều kiện nhà trường đặt quy định rõ để tránh sao chép thụ động." }
                ]
            }),
        },
        LessonRecord {
            id: "c3-roleplay-3".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "Green Startup Pitch Q&A Session".into(),
            title_vi: "Thuyết trình & Hỏi đáp dự án Khởi nghiệp xanh".into(),
            cefr: "B1 / B2".into(),
            topic: "Innovation & Sustainability".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "Impact Investor Judge",
                "voiceRole": "academic",
                "openingEn": "Thanks for pitching your school eco-project! In one or two sentences, what specific environmental problem does your team solve?",
                "openingVi": "Cảm ơn phần giới thiệu dự án xanh của trường bạn! Trong 1–2 câu ngắn gọn, nhóm bạn đang giải quyết vấn đề môi trường cụ thể nào?",
                "goals": [
                    "Trình bày bài toán môi trường ngắn gọn, thuyết phục",
                    "Giải thích khách hàng mục tiêu và bài toán chi phí",
                    "Nhận diện rủi ro triển khai và hướng khắc phục"
                ],
                "starterHints": [
                    { "en": "We built smart sorting bins to reduce single-use plastic waste across high school campuses.", "vi": "Chúng em chế tạo thùng phân loại thông minh để giảm rác nhựa dùng một lần ở trường THPT." },
                    { "en": "Our platform helps students track daily electricity savings through gamified challenges.", "vi": "Nền tảng của chúng em giúp học sinh theo dõi tiết kiệm điện hằng ngày qua thử thách." }
                ]
            }),
        },
        LessonRecord {
            id: "c3-roleplay-4".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "Resolving Lost Luggage at the Airport".into(),
            title_vi: "Xử lý thất lạc hành lý tại sân bay khi đi du học".into(),
            cefr: "B1 / B2".into(),
            topic: "Real-World Travel".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "persona": "Airline Baggage Service Agent",
                "voiceRole": "academic",
                "openingEn": "Hello! I see you've arrived at the Baggage Claim Assistance counter. How can I help you today?",
                "openingVi": "Xin chào! Tôi thấy bạn vừa đến quầy Hỗ trợ Hành lý. Hôm nay tôi có thể giúp gì cho bạn?",
                "goals": [
                    "Trình bày sự cố thất lạc vali lịch sự, rõ ràng",
                    "Mô tả chi tiết màu sắc/đặc điểm vali và mã thẻ",
                    "Xác nhận phương thức giao nhận và cảm ơn"
                ],
                "starterHints": [
                    { "en": "Excuse me, my checked suitcase didn't arrive on the baggage carousel from flight VN402.", "vi": "Xin lỗi, vali ký gửi của tôi trên chuyến bay VN402 đã không xuất hiện trên băng chuyền." },
                    { "en": "Could you help me file a missing luggage report, please?", "vi": "Bạn có thể giúp tôi lập biên bản thất lạc hành lý được không?" }
                ]
            }),
        },
    ]
}

#[allow(clippy::too_many_arguments)]
fn pq(
    id: &str,
    order_index: i32,
    target_level: &str,
    skill_tag: &str,
    prompt_en: &str,
    prompt_vi: &str,
    options: [&str; 4],
    correct_index: usize,
    explanation_vi: &str,
) -> PlacementQuestion {
    PlacementQuestion {
        id: id.to_string(),
        order_index,
        target_level: target_level.to_string(),
        skill_tag: skill_tag.to_string(),
        prompt_en: prompt_en.to_string(),
        prompt_vi: prompt_vi.to_string(),
        options: options.into_iter().map(|s| s.to_string()).collect(),
        correct_index,
        explanation_vi: explanation_vi.to_string(),
    }
}

pub fn default_placement_questions() -> Vec<PlacementQuestion> {
    vec![
        pq(
            "pt-1",
            1,
            "cap1",
            "vocabulary",
            "Look at the picture clue: 'It is yellow, sweet, and monkeys love eating it.' What is it?",
            "Vật gì màu vàng, vị ngọt và các chú khỉ rất thích ăn?",
            ["A ruler", "A banana", "A notebook", "A bicycle"],
            1,
            "'Banana' nghĩa là quả chuối.",
        ),
        pq(
            "pt-2",
            2,
            "cap1",
            "grammar",
            "She ______ two cute cats at home.",
            "Chọn từ đúng điền vào chỗ trống:",
            ["have", "having", "has", "are"],
            2,
            "Chủ ngữ số ít 'She' đi với 'has'.",
        ),
        pq(
            "pt-3",
            3,
            "cap1",
            "communication",
            "A: 'Thank you for helping me!' — B: '______'",
            "Cách đáp lại lịch sự khi có người cảm ơn bạn:",
            ["See you yesterday!", "You're welcome!", "I am ten!", "Open the door!"],
            1,
            "'You're welcome!' nghĩa là 'Không có chi đâu!'.",
        ),
        pq(
            "pt-4",
            4,
            "cap2",
            "grammar",
            "While I ______ my homework last night, my friend called me.",
            "Chọn thì quá khứ phù hợp:",
            ["do", "did", "was doing", "have done"],
            2,
            "Hành động đang diễn ra trong quá khứ ('was doing') thì có hành động khác xen vào ('called').",
        ),
        pq(
            "pt-5",
            5,
            "cap2",
            "vocabulary",
            "To protect the environment, we should ______ plastic bottles instead of throwing them away.",
            "Chọn động từ phù hợp với ngữ cảnh bảo vệ môi trường:",
            ["recycle", "pollute", "waste", "destroy"],
            0,
            "'Recycle' nghĩa là tái chế.",
        ),
        pq(
            "pt-6",
            6,
            "cap2",
            "reading",
            "Although the weather was freezing, the volunteers stayed until noon. This means:",
            "Câu nào đồng nghĩa với câu trên?",
            [
                "They left early because it was cold.",
                "They stayed despite the very cold weather.",
                "The weather was hot at noon.",
                "Nobody came to volunteer.",
            ],
            1,
            "'Although' (mặc dù) tương đương với 'despite' (bất chấp thời tiết rất lạnh).",
        ),
        pq(
            "pt-7",
            7,
            "cap3",
            "vocabulary",
            "Urban planners planted rooftop gardens to ______ the extreme summer heat.",
            "Chọn từ vựng học thuật phù hợp nhất:",
            ["exaggerate", "mitigate", "prohibit", "neglect"],
            1,
            "'Mitigate' nghĩa là giảm nhẹ tác động xấu (giảm nhiệt mùa hè).",
        ),
        pq(
            "pt-8",
            8,
            "cap3",
            "grammar",
            "Had we invested in renewable energy earlier, air pollution ______ significantly lower today.",
            "Đảo ngữ câu điều kiện hỗn hợp loại 3–2:",
            ["will be", "would have been", "would be", "is"],
            2,
            "Kết quả ở hiện tại ('today') nên mệnh đề chính dùng điều kiện loại 2: 'would be'.",
        ),
        pq(
            "pt-9",
            9,
            "cap3",
            "writing",
            "Which transition best introduces a contrasting academic argument?",
            "Từ nối nào phù hợp để mở đầu ý tương phản trong bài luận?",
            ["Furthermore,", "Consequently,", "Nevertheless,", "Similarly,"],
            2,
            "'Nevertheless,' (Tuy nhiên / Dẫu vậy) dùng để chuyển sang lập luận tương phản.",
        ),
    ]
}

pub fn starter_vocab_for_level(profile_id: &str, school_level: &str) -> Vec<AddVocabInput> {
    match school_level {
        "cap1" => vec![
            v(profile_id, "school bag", "/skuːl bæɡ/", "cặp sách", "noun", "My school bag is blue.", "Cặp sách của mình màu xanh.", "cap1"),
            v(profile_id, "giraffe", "/dʒəˈrɑːf/", "hươu cao cổ", "noun", "The giraffe has a long neck.", "Hươu cao cổ có cái cổ dài.", "cap1"),
            v(profile_id, "bright", "/braɪt/", "tươi sáng, rực rỡ", "adjective", "The morning sun is bright.", "Nắng buổi sáng thật rực rỡ.", "cap1"),
            v(profile_id, "delicious", "/dɪˈlɪʃəs/", "ngon miệng", "adjective", "This apple is delicious!", "Quả táo này ngon tuyệt!", "cap1"),
            v(profile_id, "together", "/təˈɡeðər/", "cùng nhau", "adverb", "We play games together.", "Chúng mình chơi trò chơi cùng nhau.", "cap1"),
            v(profile_id, "notebook", "/ˈnoʊtbʊk/", "quyển vở", "noun", "Write the word in your notebook.", "Hãy viết từ này vào vở của con.", "cap1"),
        ],
        "cap2" => vec![
            v(profile_id, "recycle", "/ˌriːˈsaɪkəl/", "tái chế", "verb", "We recycle paper at school.", "Chúng mình tái chế giấy ở trường.", "cap2"),
            v(profile_id, "opposite", "/ˈɒpəzɪt/", "đối diện", "preposition", "The library is opposite the park.", "Thư viện nằm đối diện công viên.", "cap2"),
            v(profile_id, "balance", "/ˈbæləns/", "cân bằng", "verb", "Balance study time and rest.", "Hãy cân bằng thời gian học và nghỉ.", "cap2"),
            v(profile_id, "notifications", "/ˌnoʊtɪfɪˈkeɪʃənz/", "thông báo", "noun", "Mute notifications while reading.", "Tắt thông báo khi đang đọc bài.", "cap2"),
            v(profile_id, "confident", "/ˈkɒnfɪdənt/", "tự tin", "adjective", "Practice makes you confident.", "Luyện tập giúp bạn tự tin hơn.", "cap2"),
            v(profile_id, "project", "/ˈprɒdʒekt/", "dự án", "noun", "Our science project won first prize.", "Dự án khoa học của nhóm mình đạt giải nhất.", "cap2"),
        ],
        _ => vec![
            v(profile_id, "irreplaceable", "/ˌɪrɪˈpleɪsəbəl/", "không thể thay thế", "adjective", "Human empathy is irreplaceable.", "Sự thấu cảm của con người là không thể thay thế.", "cap3"),
            v(profile_id, "cultivate", "/ˈkʌltɪveɪt/", "trau dồi, nuôi dưỡng", "verb", "Cultivate lifelong learning habits.", "Hãy trau dồi thói quen học tập suốt đời.", "cap3"),
            v(profile_id, "mitigate", "/ˈmɪtɪɡeɪt/", "giảm nhẹ", "verb", "Trees mitigate urban heat.", "Cây xanh giúp giảm nhẹ nhiệt độ đô thị.", "cap3"),
            v(profile_id, "criteria", "/kraɪˈtɪriə/", "các tiêu chí", "noun", "Set clear criteria before deciding.", "Đặt tiêu chí rõ ràng trước khi quyết định.", "cap3"),
            v(profile_id, "sustainable", "/səˈsteɪnəbəl/", "bền vững", "adjective", "Seek sustainable solutions.", "Tìm kiếm các giải pháp bền vững.", "cap3"),
            v(profile_id, "perspective", "/pərˈspektɪv/", "góc nhìn, quan điểm", "noun", "From my perspective, reading matters.", "Theo góc nhìn của tôi, đọc sách rất quan trọng.", "cap3"),
        ],
    }
}

#[allow(clippy::too_many_arguments)]
fn v(
    profile_id: &str,
    word: &str,
    phonetic: &str,
    meaning_vi: &str,
    pos: &str,
    example_en: &str,
    example_vi: &str,
    school_level: &str,
) -> AddVocabInput {
    AddVocabInput {
        profile_id: profile_id.to_string(),
        word: word.to_string(),
        phonetic: phonetic.to_string(),
        meaning_vi: meaning_vi.to_string(),
        part_of_speech: pos.to_string(),
        example_en: example_en.to_string(),
        example_vi: example_vi.to_string(),
        school_level: school_level.to_string(),
    }
}

