use crate::models::{
    AddVocabInput, BenchmarkAssessment, BenchmarkQuestion, LessonRecord, PlacementQuestion,
};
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
            id: "c1-listen-3".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Weather Forecast & Fun Rainy Clothes".into(),
            title_vi: "Dự báo thời tiết & Trang phục ngày mưa nắng".into(),
            cefr: "A1".into(),
            topic: "Weather & Clothes".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Good morning, kids! Look outside the window. Yesterday it was very sunny and warm, so we wore green T-shirts and caps. Today the sky has gray clouds and a cool wind. Please put on your yellow raincoat and blue boots before going to school!",
                "translationVi": "Chào buổi sáng các bạn nhỏ! Hãy nhìn ra ngoài cửa sổ kìa. Hôm qua trời rất nắng và ấm áp, nên chúng mình mặc áo phông xanh lá và đội mũ lưỡi trai. Hôm nay bầu trời có mây xám và gió mát. Hãy mặc áo mưa màu vàng và đi ủng xanh dương trước khi đến trường nhé!",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What was the weather like yesterday?",
                        "options": ["Snowy and cold", "Sunny and warm", "Stormy and dark", "Foggy all day"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nói rõ: 'Yesterday it was very sunny and warm'."
                    },
                    {
                        "type": "mcq",
                        "question": "What color is the raincoat?",
                        "options": ["Green", "Blue", "Yellow", "Orange"],
                        "correctIndex": 2,
                        "explanationVi": "Cô giáo dặn: 'put on your yellow raincoat' -> áo mưa màu vàng."
                    }
                ],
                "fillBlank": {
                    "sentence": "Please put on your yellow raincoat and blue ______ before going to school!",
                    "answer": "boots",
                    "hintVi": "Đôi ủng đi mưa (số nhiều)"
                },
                "dictation": "Today the sky has gray clouds and a cool wind."
            }),
        },
        LessonRecord {
            id: "c1-listen-4".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Happy Tet Holiday with Grandparents".into(),
            title_vi: "Tết sum vầy ấm áp bên Ông Bà".into(),
            cefr: "A1".into(),
            topic: "Tet & Family".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "script": "Tet is my favorite holiday of the year! Before Tet, my mom cleans the living room and buys yellow apricot flowers. On New Year's Eve, our family cooks delicious banh chung together. In the morning, Grandpa gives me a shiny red envelope and wishes me good health.",
                "translationVi": "Tết là ngày lễ yêu thích nhất trong năm của mình! Trước Tết, mẹ dọn phòng khách và mua hoa mai vàng. Vào đêm Giao thừa, gia đình mình cùng gói và nấu bánh chưng thơm ngon. Sáng mùng Một, Ông tặng mình phong bao lì xì đỏ thắm và chúc mình mạnh khỏe.",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What does Mom buy before Tet?",
                        "options": ["Pink balloons", "Yellow apricot flowers", "Paper lanterns", "Toy cars"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn nghe nhắc đến: 'buys yellow apricot flowers' (hoa mai vàng)."
                    },
                    {
                        "type": "mcq",
                        "question": "Who gives a shiny red envelope in the morning?",
                        "options": ["Grandpa", "Uncle", "Big sister", "Teacher"],
                        "correctIndex": 0,
                        "explanationVi": "Câu cuối nói: 'Grandpa gives me a shiny red envelope'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Grandpa gives me a shiny red ______ and wishes me good health.",
                    "answer": "envelope",
                    "hintVi": "Phong bao lì xì"
                },
                "dictation": "Tet is my favorite holiday of the year."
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
            id: "c1-speak-2".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Phonics: Short vs. Long Vowels".into(),
            title_vi: "Phonics: Phân biệt nguyên âm ngắn & dài".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Phonics Vowels".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "I see a big ship and a white sheep.",
                        "ipa": "/aɪ siː ə bɪɡ ʃɪp ænd ə waɪt ʃiːp/",
                        "meaningVi": "Mình nhìn thấy một con tàu lớn và một chú cừu trắng.",
                        "focusTipVi": "Phân biệt rõ 'ship' (/ɪ/ ngắn, dứt khoát) và 'sheep' (/iː/ kéo dài hơn)."
                    },
                    {
                        "text": "A happy cat eats a sweet cake.",
                        "ipa": "/ə ˈhæpi kæt iːts ə swiːt keɪk/",
                        "meaningVi": "Một chú mèo vui vẻ ăn một miếng bánh ngọt.",
                        "focusTipVi": "'Cat' dùng âm /æ/ mở miệng rộng; 'cake' dùng nguyên âm đôi /eɪ/."
                    },
                    {
                        "text": "Please sit down on the clean seat.",
                        "ipa": "/pliːz sɪt daʊn ɒn ðə kliːn siːt/",
                        "meaningVi": "Xin mời ngồi xuống chiếc ghế sạch sẽ.",
                        "focusTipVi": "Âm 'sit' đọc ngắn (/ɪ/), còn 'seat' kéo dài âm /iː/ và bật nhẹ /t/ cuối."
                    },
                    {
                        "text": "Put the red toy box inside the boat.",
                        "ipa": "/pʊt ðə red tɔɪ bɒks ɪnˈsaɪd ðə boʊt/",
                        "meaningVi": "Đặt hộp đồ chơi màu đỏ vào trong chiếc thuyền.",
                        "focusTipVi": "'Box' bật đủ âm gió /ks/ ở cuối từ nhé!"
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-speak-3".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Phonics: Final Sounds /s/, /z/, /sh/, /ch/".into(),
            title_vi: "Phonics: Luyện bật âm cuối /s/, /z/, /ʃ/, /tʃ/".into(),
            cefr: "A1".into(),
            topic: "Phonics Final Consonants".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "My sister washes her face and brushes her teeth.",
                        "ipa": "/maɪ ˈsɪstər ˈwɒʃɪz hɜːr feɪs ænd ˈbrʌʃɪz hɜːr tiːθ/",
                        "meaningVi": "Chị gái mình rửa mặt và đánh răng.",
                        "focusTipVi": "Âm đuôi '-es' sau 'wash' và 'brush' đọc rõ thành /ɪz/, đừng bỏ sót!"
                    },
                    {
                        "text": "Three cute cats chase the orange fish.",
                        "ipa": "/θriː kjuːt kæts tʃeɪs ði ˈɒrɪndʒ fɪʃ/",
                        "meaningVi": "Ba chú mèo dễ thương đuổi theo chú cá màu cam.",
                        "focusTipVi": "Chú ý /ts/ ở 'cats', /tʃ/ ở 'chase' và cong nhẹ môi ở âm /ʃ/ trong 'fish'."
                    },
                    {
                        "text": "Ben eats a warm sandwich for lunch.",
                        "ipa": "/ben iːts ə wɔːrm ˈsænwɪtʃ fɔːr lʌntʃ/",
                        "meaningVi": "Ben ăn một chiếc bánh mì kẹp ấm cho bữa trưa.",
                        "focusTipVi": "Hai từ kết thúc bằng âm /tʃ/ mạnh là 'sandwich' và 'lunch'."
                    },
                    {
                        "text": "Mom watches a funny cartoon on Sunday.",
                        "ipa": "/mɒm ˈwɒtʃɪz ə ˈfʌni kɑːrˈtuːn ɒn ˈsʌndeɪ/",
                        "meaningVi": "Mẹ xem một bộ phim hoạt hình vui nhộn vào Chủ Nhật.",
                        "focusTipVi": "Đừng quên đọc đủ 2 âm tiết và đuôi /ɪz/ ở 'watches'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-speak-4".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Colors, Numbers & Weather Talk".into(),
            title_vi: "Luyện nói về Màu sắc, Số đếm & Thời tiết".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Daily Talk".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "There are twelve colorful crayons on my desk.",
                        "ipa": "/ðeər ɑːr twelv ˈkʌlərfəl ˈkreɪɒnz ɒn maɪ desk/",
                        "meaningVi": "Có mười hai cây bút sáp màu trên bàn của mình.",
                        "focusTipVi": "Đọc liền 'There are' và bật rõ âm /v/ trong 'twelve', /z/ trong 'crayons'."
                    },
                    {
                        "text": "It is windy today, so let us fly a big kite!",
                        "ipa": "/ɪt ɪz ˈwɪndi təˈdeɪ, soʊ let ʌs flaɪ ə bɪɡ kaɪt/",
                        "meaningVi": "Hôm nay trời có gió, chúng mình cùng thả diều lớn nhé!",
                        "focusTipVi": "Nhấn giọng vui tươi vào 'windy' và 'big kite'."
                    },
                    {
                        "text": "My favorite fruit is sweet purple grapes.",
                        "ipa": "/maɪ ˈfeɪvərɪt fruːt ɪz swiːt ˈpɜːrpəl ɡreɪps/",
                        "meaningVi": "Trái cây yêu thích của mình là nho tím ngọt.",
                        "focusTipVi": "Chú ý phụ âm ghép /fr/ trong 'fruit' và /gr/ trong 'grapes'."
                    },
                    {
                        "text": "Happy New Year! I wish you joy and good luck!",
                        "ipa": "/ˈhæpi njuː jɪər! aɪ wɪʃ juː dʒɔɪ ænd ɡʊd lʌk/",
                        "meaningVi": "Chúc mừng năm mới! Chúc bạn niềm vui và may mắn!",
                        "focusTipVi": "Bật rõ âm /ʃ/ trong 'wish' và âm /k/ cuối từ 'luck'."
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
            id: "c1-read-2".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Colors and Numbers in My Toy Box".into(),
            title_vi: "Màu sắc & Số đếm trong hộp đồ chơi".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Colors & Numbers".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "Look inside my wooden toy box! I count ten colorful toys. There are four red toy cars and three shiny green robots. At the bottom, I find two soft yellow ducks and one purple teddy bear. Every evening, I count all my toys before bedtime so none get lost!",
                "translationVi": "Hãy nhìn vào hộp đồ chơi bằng gỗ của mình nhé! Mình đếm được mười món đồ chơi sặc sỡ. Có bốn chiếc xe đồ chơi màu đỏ và ba chú rô-bốt xanh lá bóng loáng. Ở dưới đáy, mình thấy hai chú vịt vàng mềm mại và một chú gấu bông màu tím. Mỗi tối, mình đều đếm đủ đồ chơi trước giờ ngủ để không bị thất lạc món nào!",
                "glossary": {
                    "wooden": { "phonetic": "/ˈwʊdən/", "partOfSpeech": "adjective", "meaningVi": "bằng gỗ", "explanationVi": "Làm từ chất liệu gỗ tự nhiên.", "exampleEn": "This is a small wooden box.", "exampleVi": "Đây là một chiếc hộp gỗ nhỏ." },
                    "count": { "phonetic": "/kaʊnt/", "partOfSpeech": "verb", "meaningVi": "đếm số", "explanationVi": "Đọc lần lượt từng con số 1, 2, 3...", "exampleEn": "Let's count from one to ten.", "exampleVi": "Hãy cùng đếm từ một đến mười." },
                    "colorful": { "phonetic": "/ˈkʌlərfəl/", "partOfSpeech": "adjective", "meaningVi": "nhiều màu sắc, sặc sỡ", "explanationVi": "Có nhiều màu tươi sáng đẹp mắt.", "exampleEn": "She draws a colorful rainbow.", "exampleVi": "Bạn ấy vẽ một cầu vồng sặc sỡ." },
                    "shiny": { "phonetic": "/ˈʃaɪni/", "partOfSpeech": "adjective", "meaningVi": "sáng bóng, lấp lánh", "explanationVi": "Bề mặt phản chiếu ánh sáng rực rỡ.", "exampleEn": "The robot has shiny metal arms.", "exampleVi": "Chú rô-bốt có cánh tay kim loại sáng bóng." },
                    "bedtime": { "phonetic": "/ˈbedtaɪm/", "partOfSpeech": "noun", "meaningVi": "giờ đi ngủ", "explanationVi": "Khoảng thời gian buổi tối chuẩn bị lên giường ngủ.", "exampleEn": "Mom reads me a story at bedtime.", "exampleVi": "Mẹ đọc truyện cho mình nghe vào giờ đi ngủ." }
                },
                "questions": [
                    {
                        "question": "How many red toy cars are in the box?",
                        "options": ["Two", "Three", "Four", "Ten"],
                        "correctIndex": 2,
                        "explanationVi": "Câu văn viết: 'There are four red toy cars' -> 4 chiếc xe."
                    },
                    {
                        "question": "Why does the child count toys every evening?",
                        "options": ["To paint them", "So none get lost", "To give them away", "To wash the box"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối giải thích: 'so none get lost!' (để không món nào bị mất)."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-3".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Yummy Breakfast: Noodle Soup & Fresh Fruit".into(),
            title_vi: "Bữa sáng ngon miệng: Phở nóng & Trái cây tươi".into(),
            cefr: "A1".into(),
            topic: "Food & Drinks".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "Every Saturday morning, Dad and I walk to a small street shop near our house. I love eating a warm bowl of chicken Pho with green onions. After breakfast, we buy sweet mangoes and cold orange juice from the market. Healthy food gives us great energy to play soccer all morning!",
                "translationVi": "Mỗi sáng thứ Bảy, bố và mình đi bộ ra một quán nhỏ gần nhà. Mình thích ăn một bát phở gà nóng hổi với hành lá xanh. Sau bữa sáng, hai bố con mua xoài ngọt và nước cam mát lạnh ở chợ. Món ăn lành mạnh mang lại cho chúng mình thật nhiều năng lượng để chơi đá bóng suốt buổi sáng!",
                "glossary": {
                    "breakfast": { "phonetic": "/ˈbrekfəst/", "partOfSpeech": "noun", "meaningVi": "bữa ăn sáng", "explanationVi": "Bữa ăn đầu tiên trong ngày sau khi thức dậy.", "exampleEn": "I eat breakfast at seven o'clock.", "exampleVi": "Mình ăn sáng lúc bảy giờ." },
                    "bowl": { "phonetic": "/boʊl/", "partOfSpeech": "noun", "meaningVi": "cái bát, tô", "explanationVi": "Vật dụng hình tròn sâu lòng dùng đựng cơm, canh hoặc phở.", "exampleEn": "Mom gives me a bowl of hot soup.", "exampleVi": "Mẹ đưa mình một bát súp nóng." },
                    "sweet": { "phonetic": "/swiːt/", "partOfSpeech": "adjective", "meaningVi": "ngọt ngào", "explanationVi": "Có vị ngọt như đường, mật ong hoặc quả chín.", "exampleEn": "Ripe mangoes taste very sweet.", "exampleVi": "Xoài chín có vị rất ngọt." },
                    "healthy": { "phonetic": "/ˈhelθi/", "partOfSpeech": "adjective", "meaningVi": "tốt cho sức khỏe", "explanationVi": "Giúp cơ thể khỏe mạnh, dẻo dai.", "exampleEn": "Fresh fruit is healthy food.", "exampleVi": "Trái cây tươi là thực phẩm tốt cho sức khỏe." },
                    "energy": { "phonetic": "/ˈenərdʒi/", "partOfSpeech": "noun", "meaningVi": "năng lượng, sức lực", "explanationVi": "Sức mạnh giúp bạn chạy nhảy, vui chơi và học tập.", "exampleEn": "Breakfast gives kids energy to learn.", "exampleVi": "Bữa sáng cho trẻ em năng lượng để học tập." }
                },
                "questions": [
                    {
                        "question": "Who goes to the street shop with the narrator?",
                        "options": ["Mom", "Dad", "Grandma", "Uncle"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu tiên nêu rõ: 'Dad and I walk to a small street shop'."
                    },
                    {
                        "question": "What fruit and drink do they buy at the market?",
                        "options": ["Apples and tea", "Mangoes and orange juice", "Bananas and milk", "Grapes and water"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc viết: 'we buy sweet mangoes and cold orange juice'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-4".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Helping Grandma Prepare for Tet".into(),
            title_vi: "Cùng Bà chuẩn bị đón Tết vui vẻ".into(),
            cefr: "A1".into(),
            topic: "Family & Tet".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "Lunar New Year is coming next week! Today I help my kind grandma wash green dong leaves in the yard. My cousin folds neat paper lanterns to hang near the front door. Later, Grandma teaches us how to wrap square sticky rice cakes. Everyone smiles loudly because Tet brings our whole family home!",
                "translationVi": "Tết Nguyên Đán sắp đến vào tuần tới rồi! Hôm nay mình giúp bà nội hiền hậu rửa lá dong xanh ngoài sân. Anh họ mình gấp những chiếc đèn lồng giấy gọn gàng để treo trước cửa nhà. Sau đó, bà dạy chúng mình cách gói bánh chưng vuông vắn. Ai cũng cười rạng rỡ vì Tết đưa cả đại gia đình sum họp bên nhau!",
                "glossary": {
                    "kind": { "phonetic": "/kaɪnd/", "partOfSpeech": "adjective", "meaningVi": "tốt bụng, hiền hậu", "explanationVi": "Biết yêu thương và giúp đỡ người khác.", "exampleEn": "My grandma is very kind to animals.", "exampleVi": "Bà mình rất hiền và yêu quý động vật." },
                    "yard": { "phonetic": "/jɑːrd/", "partOfSpeech": "noun", "meaningVi": "cái sân", "explanationVi": "Khoảng đất trống ngay trước hoặc sau ngôi nhà.", "exampleEn": "We play badminton in the yard.", "exampleVi": "Chúng mình chơi cầu lông ngoài sân." },
                    "lantern": { "phonetic": "/ˈlæntərn/", "partOfSpeech": "noun", "meaningVi": "đèn lồng", "explanationVi": "Chiếc đèn có khung bọc giấy hoặc vải dùng trang trí lễ hội.", "exampleEn": "Red lanterns shine brightly at night.", "exampleVi": "Đèn lồng đỏ tỏa sáng rực rỡ vào ban đêm." },
                    "wrap": { "phonetic": "/ræp/", "partOfSpeech": "verb", "meaningVi": "gói, bọc lại", "explanationVi": "Dùng lá hoặc giấy bọc kín một vật hay món ăn.", "exampleEn": "Can you help me wrap this gift?", "exampleVi": "Bạn giúp mình gói món quà này được không?" },
                    "square": { "phonetic": "/skwer/", "partOfSpeech": "adjective", "meaningVi": "hình vuông", "explanationVi": "Có 4 cạnh bằng nhau như chiếc bánh chưng.", "exampleEn": "Banh chung has a square shape.", "exampleVi": "Bánh chưng có hình vuông." }
                },
                "questions": [
                    {
                        "question": "What does the narrator help Grandma wash?",
                        "options": ["Red lanterns", "Green dong leaves", "Toy cars", "White shirts"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc viết: 'help my kind grandma wash green dong leaves'."
                    },
                    {
                        "question": "What shape are the sticky rice cakes Grandma teaches them to wrap?",
                        "options": ["Round", "Triangle", "Square", "Star"],
                        "correctIndex": 2,
                        "explanationVi": "Trong bài viết: 'wrap square sticky rice cakes' (hình vuông)."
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
        LessonRecord {
            id: "c1-write-2".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "My Lovely Family at Home".into(),
            title_vi: "Viết 3–5 câu giới thiệu Gia đình yêu thương".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Family".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "promptEn": "Write 3 to 5 simple sentences about your family: how many people live together, who they are, and one activity you love doing together on Sundays.",
                "promptVi": "Con hãy viết 3–5 câu ngắn kể về gia đình mình: nhà có mấy người, gồm những ai, và cả nhà thích làm gì cùng nhau vào Chủ Nhật nhé.",
                "wordBank": ["family", "father", "mother", "kind", "together", "happy", "cook", "park"],
                "starterTemplate": "There are four people in my family. My father is tall and kind. On Sundays, we cook dinner together and feel very happy!",
                "minWords": 15,
                "maxWords": 65
            }),
        },
        LessonRecord {
            id: "c1-write-3".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "My Favorite Food and Drink".into(),
            title_vi: "Viết 3–5 câu về Món ăn & Đồ uống con thích nhất".into(),
            cefr: "A1".into(),
            topic: "Food & Drinks".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "promptEn": "Write 3 to 5 sentences describing your favorite food and drink. Tell us their color or taste and when you usually enjoy them.",
                "promptVi": "Viết 3–5 câu miêu tả món ăn và đồ uống con yêu thích nhất, nêu màu sắc/hương vị và khi nào con thường ăn nhé.",
                "wordBank": ["favorite", "delicious", "sweet", "fresh", "milk", "noodles", "breakfast", "healthy"],
                "starterTemplate": "My favorite food is chicken noodles because it is warm and delicious. I also drink fresh orange juice every morning!",
                "minWords": 15,
                "maxWords": 65
            }),
        },
        LessonRecord {
            id: "c1-write-4".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "Sunny Weather & Weekend Fun".into(),
            title_vi: "Viết 4–5 câu về Thời tiết đẹp & Kế hoạch cuối tuần".into(),
            cefr: "A1".into(),
            topic: "Weather & Weekend".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "promptEn": "Write 4 to 5 sentences about a sunny Saturday or Sunday. Mention what clothes you wear and what fun outdoor game you play.",
                "promptVi": "Viết 4–5 câu về một ngày cuối tuần nắng đẹp: con mặc trang phục gì và chơi trò chơi ngoài trời nào vui nhất.",
                "wordBank": ["sunny", "bright", "cap", "T-shirt", "kite", "bicycle", "friends", "laugh"],
                "starterTemplate": "Today is sunny and bright! I wear my favorite yellow T-shirt and blue cap. I fly a big kite with my friends in the park.",
                "minWords": 18,
                "maxWords": 75
            }),
        },
        LessonRecord {
            id: "c1-roleplay-5".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Shopping for New Tet Clothes with Buddy Bear".into(),
            title_vi: "Đi chọn áo mới đón Tết cùng bạn Gấu Bông".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Clothes & Tet Holiday".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Cheerful Shop Friend (Buddy Bear)",
                "voiceRole": "kid_friendly",
                "openingEn": "Happy almost-Tet! Look at our colorful clothes rack! What new outfit do you want to wear for Tet holiday?",
                "openingVi": "Sắp đến Tết rồi! Hãy nhìn giá quần áo rực rỡ này xem! Con muốn chọn bộ đồ mới nào để mặc ngày Tết?",
                "goals": [
                    "Chọn loại trang phục con thích (áo khoác, váy, áo phông)",
                    "Nói màu sắc hoặc kích cỡ phù hợp",
                    "Hỏi giá và nói lời chúc Tết / cảm ơn"
                ],
                "starterHints": [
                    { "en": "I would like a red sweater for Tet, please!", "vi": "Con muốn chọn một chiếc áo len màu đỏ mặc Tết ạ!" },
                    { "en": "I like the yellow dress because it is bright.", "vi": "Con thích chiếc váy vàng vì màu thật rực rỡ." }
                ]
            }),
        },
        LessonRecord {
            id: "c1-listen-5".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "My School Timetable & Favorite Subjects".into(),
            title_vi: "Thời khóa biểu & Môn học yêu thích của em".into(),
            cefr: "A1".into(),
            topic: "School & Subjects".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Hello friends! On Monday morning, I have Math and English. English is my favorite subject because my teacher plays fun word games. On Tuesday afternoon, our class has Music and Art. After school, we play badminton in the yard!",
                "translationVi": "Chào các bạn! Sáng thứ Hai, mình có tiết Toán và Tiếng Anh. Tiếng Anh là môn học yêu thích của mình vì cô giáo hay cho chơi trò ghép từ rất vui. Chiều thứ Ba, lớp mình học Âm nhạc và Mỹ thuật. Sau giờ học, chúng mình chơi cầu lông ngoài sân!",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "Which subject does the speaker like best?",
                        "options": ["Math", "English", "Science", "History"],
                        "correctIndex": 1,
                        "explanationVi": "Bạn nhỏ nói: 'English is my favorite subject'."
                    },
                    {
                        "type": "mcq",
                        "question": "When does the class have Music and Art?",
                        "options": ["Monday morning", "Tuesday afternoon", "Friday morning", "Sunday evening"],
                        "correctIndex": 1,
                        "explanationVi": "Trong bài có câu: 'On Tuesday afternoon, our class has Music and Art'."
                    }
                ],
                "fillBlank": {
                    "sentence": "English is my favorite ______ because my teacher plays fun word games.",
                    "answer": "subject",
                    "hintVi": "Môn học"
                },
                "dictation": "On Tuesday afternoon, our class has Music and Art."
            }),
        },
        LessonRecord {
            id: "c1-listen-6".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Happy Birthday Party at Home".into(),
            title_vi: "Tiệc sinh nhật vui nhộn tại nhà".into(),
            cefr: "A1".into(),
            topic: "Birthday & Parties".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Today is Linh's eighth birthday! Her living room has eight pink balloons and a big chocolate cake with glowing candles. Five friends come and sing the birthday song loudly. Linh opens a cute blue backpack gift from her aunt.",
                "translationVi": "Hôm nay là sinh nhật lần thứ tám của Linh! Phòng khách nhà bạn ấy có tám quả bóng bay hồng và một chiếc bánh kem sô-cô-la lớn với những ngọn nến lung linh. Năm người bạn đến chơi và hát vang bài chúc mừng sinh nhật. Linh mở món quà là chiếc ba lô xanh dương xinh xắn từ cô của mình.",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "How old is Linh today?",
                        "options": ["Six", "Seven", "Eight", "Nine"],
                        "correctIndex": 2,
                        "explanationVi": "Bài nghe nói: 'Today is Linh's eighth birthday!' -> 8 tuổi."
                    },
                    {
                        "type": "mcq",
                        "question": "What gift does Linh get from her aunt?",
                        "options": ["A red bike", "A blue backpack", "A yellow kite", "A teddy bear"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối nói: 'Linh opens a cute blue backpack gift from her aunt'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Her living room has eight pink ______ and a big chocolate cake.",
                    "answer": "balloons",
                    "hintVi": "Những quả bóng bay (số nhiều)"
                },
                "dictation": "Five friends come and sing the birthday song."
            }),
        },
        LessonRecord {
            id: "c1-listen-7".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Fun Vehicles & Traffic Safety Around Town".into(),
            title_vi: "Phương tiện giao thông & Đèn xanh đèn đỏ".into(),
            cefr: "A1".into(),
            topic: "Vehicles & Safety".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Beep beep! Let us watch the busy street safely. Red buses carry many people to work. Children ride bicycles carefully and wear bright helmets. When the traffic light turns red, every car and motorbike must stop behind the white line!",
                "translationVi": "Bíp bíp! Hãy cùng quan sát con phố nhộn nhịp một cách an toàn nhé. Những chiếc xe buýt đỏ chở thật nhiều người đi làm. Các bạn nhỏ đi xe đạp cẩn thận và đội mũ bảo hiểm sáng màu. Khi đèn giao thông chuyển đỏ, mọi ô tô và xe máy đều phải dừng sau vạch trắng!",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What do children wear when riding bicycles?",
                        "options": ["Raincoats", "Bright helmets", "Heavy boots", "Caps only"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nhắc rõ: 'wear bright helmets' (đội mũ bảo hiểm sáng màu)."
                    },
                    {
                        "type": "mcq",
                        "question": "What must cars do when the traffic light is red?",
                        "options": ["Drive faster", "Turn right quickly", "Stop behind the white line", "Honk loudly"],
                        "correctIndex": 2,
                        "explanationVi": "Câu cuối nói: 'every car and motorbike must stop behind the white line!'."
                    }
                ],
                "fillBlank": {
                    "sentence": "When the traffic light turns ______, every car must stop.",
                    "answer": "red",
                    "hintVi": "Màu đỏ"
                },
                "dictation": "Children ride bicycles carefully and wear bright helmets."
            }),
        },
        LessonRecord {
            id: "c1-speak-5".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Phonics: Initial Blends (bl, cl, br, cr, pl, pr)".into(),
            title_vi: "Phonics: Cụm phụ âm đầu (bl, cl, br, cr, pl, pr)".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Phonics Blends".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "The blue clock sits cleanly beside my brown brush.",
                        "ipa": "/ðə bluː klɒk sɪts ˈkliːnli bɪˈsaɪd maɪ braʊn brʌʃ/",
                        "meaningVi": "Chiếc đồng hồ xanh nằm gọn gàng cạnh cây cọ màu nâu.",
                        "focusTipVi": "Đọc dính liền cụm phụ âm /bl/, /kl/ và /br/ — không chèn âm 'ơ' ở giữa (không đọc 'bờ-lu'!)."
                    },
                    {
                        "text": "Clever crabs crawl slowly on cool black rocks.",
                        "ipa": "/ˈklevər kræbz krɔːl ˈsloʊli ɒn kuːl blæk rɒks/",
                        "meaningVi": "Những chú cua thông minh bò chậm trên tảng đá đen mát mẻ.",
                        "focusTipVi": "Phân biệt rõ /kr/ ở 'crabs, crawl' và /kl/ ở 'clever'."
                    },
                    {
                        "text": "Please plant pretty purple flowers near the playground.",
                        "ipa": "/pliːz plɑːnt ˈprɪti ˈpɜːrpəl ˈflaʊərz nɪər ðə ˈpleɪɡraʊnd/",
                        "meaningVi": "Hãy trồng những bông hoa tím xinh xắn gần sân chơi nhé.",
                        "focusTipVi": "Bật hơi nhẹ /p/ trước khi uốn lưỡi /l/ ('plant', 'playground') và /r/ ('pretty', 'purple')."
                    },
                    {
                        "text": "My proud brother brings crispy bread for breakfast.",
                        "ipa": "/maɪ praʊd ˈbrʌðər brɪŋz ˈkrɪspi bred fɔːr ˈbrekfəst/",
                        "meaningVi": "Anh trai tự hào của mình mang bánh mì giòn cho bữa sáng.",
                        "focusTipVi": "Chú ý /pr/ ('proud') và /br/ ('brother, brings, bread, breakfast')."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-speak-6".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Phonics: Final Blends (-nd, -nt, -st) & Chores".into(),
            title_vi: "Phonics: Âm cuối (-nd, -nt, -st) & Làm việc nhà".into(),
            cefr: "A1".into(),
            topic: "Phonics & Home".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "My best friend helps sweep the dust very fast.",
                        "ipa": "/maɪ best frend helps swiːp ðə dʌst ˈveri fɑːst/",
                        "meaningVi": "Người bạn thân nhất giúp mình quét sạch bụi rất nhanh.",
                        "focusTipVi": "Bật đầy đủ cặp phụ âm cuối /st/ trong 'best, dust, fast' và /nd/ trong 'friend'."
                    },
                    {
                        "text": "Stand near the front plant and water it gently.",
                        "ipa": "/stænd nɪər ðə frʌnt plɑːnt ænd ˈwɔːtər ɪt ˈdʒentli/",
                        "meaningVi": "Đứng cạnh chậu cây phía trước và tưới nước nhẹ nhàng nhé.",
                        "focusTipVi": "Không nuốt âm /t/ ở cuối 'front' và 'plant' khi đọc chậm Shadowing."
                    },
                    {
                        "text": "I fold my soft blanket before breakfast time.",
                        "ipa": "/aɪ foʊld maɪ sɒft ˈblæŋkɪt bɪˈfɔːr ˈbrekfəst taɪm/",
                        "meaningVi": "Mình gấp chiếc chăn mềm trước giờ ăn sáng.",
                        "focusTipVi": "Chú ý bật âm /ld/ ở 'fold' và /ft/ ở 'soft'."
                    },
                    {
                        "text": "Grandma finds lost socks behind the round desk.",
                        "ipa": "/ˈɡrænmɑː faɪndz lɒst sɒks bɪˈhaɪnd ðə raʊnd desk/",
                        "meaningVi": "Bà tìm thấy những chiếc tất bị lạc sau cái bàn tròn.",
                        "focusTipVi": "Bật rõ âm cuối /sk/ trong 'desk' và /nd/ trong 'behind, round'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-5".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Helping Mom and Dad with Housework".into(),
            title_vi: "Giúp Bố Mẹ làm việc nhà thật ngoan".into(),
            cefr: "A1".into(),
            topic: "Family Chores".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "On Saturday mornings, our whole home becomes a teamwork zone! First, I neatly make my bed and put away storybooks on the shelf. Next, Dad wipes the dining table while Mom cooks soup. My little sister enjoys watering green balcony plants with her tiny watering can. Working together makes housework quick and fun!",
                "translationVi": "Vào mỗi sáng thứ Bảy, cả ngôi nhà mình trở thành khu vực làm việc nhóm! Đầu tiên, mình dọn giường gọn gàng và cất sách truyện lên kệ. Tiếp theo, bố lau bàn ăn trong khi mẹ nấu canh. Em gái nhỏ thích thú tưới những chậu cây xanh ngoài ban công bằng chiếc bình tưới tí hon. Làm cùng nhau giúp việc nhà vừa nhanh vừa vui!",
                "glossary": {
                    "chore": { "phonetic": "/tʃɔːr/", "partOfSpeech": "noun", "meaningVi": "việc vặt trong nhà", "explanationVi": "Các công việc giúp đỡ gia đình như quét nhà, rửa bát, gấp chăn.", "exampleEn": "Watering plants is my favorite chore.", "exampleVi": "Tưới cây là việc nhà yêu thích của mình." },
                    "neatly": { "phonetic": "/ˈniːtli/", "partOfSpeech": "adverb", "meaningVi": "gọn gàng, ngăn nắp", "explanationVi": "Sắp xếp đồ đạc ngay ngắn và sạch sẽ.", "exampleEn": "Please fold your clothes neatly.", "exampleVi": "Con hãy gấp quần áo thật gọn gàng nhé." },
                    "shelf": { "phonetic": "/ʃelf/", "partOfSpeech": "noun", "meaningVi": "giá sách, cái kệ", "explanationVi": "Tấm gỗ hoặc khung gắn tường dùng để xếp sách vở, đồ chơi.", "exampleEn": "Put the comic book on the shelf.", "exampleVi": "Hãy đặt quyển truyện tranh lên kệ." },
                    "wipe": { "phonetic": "/waɪp/", "partOfSpeech": "verb", "meaningVi": "lau chùi", "explanationVi": "Dùng khăn sạch lau bề mặt bàn ghế hoặc bảng.", "exampleEn": "Dad wipes the table after dinner.", "exampleVi": "Bố lau bàn sau bữa tối." },
                    "balcony": { "phonetic": "/ˈbælkəni/", "partOfSpeech": "noun", "meaningVi": "ban công", "explanationVi": "Phần sân nhỏ nhô ra bên ngoài tầng trên của ngôi nhà.", "exampleEn": "We grow flowers on the sunny balcony.", "exampleVi": "Nhà mình trồng hoa ngoài ban công đầy nắng." }
                },
                "questions": [
                    {
                        "question": "What does the narrator do first on Saturday morning?",
                        "options": ["Cooks chicken soup", "Makes the bed and puts away storybooks", "Wipes the dining table", "Buys balloons"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc viết: 'First, I neatly make my bed and put away storybooks on the shelf'."
                    },
                    {
                        "question": "What does the little sister enjoy doing?",
                        "options": ["Washing toy cars", "Watering balcony plants", "Sweeping the yard", "Painting pictures"],
                        "correctIndex": 1,
                        "explanationVi": "Câu văn nêu: 'My little sister enjoys watering green balcony plants'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-6".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Exciting Vehicles Around Our City".into(),
            title_vi: "Các phương tiện thú vị quanh Thành phố".into(),
            cefr: "A1".into(),
            topic: "Transport".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "Look at how people travel across our busy town! Many students ride bright bicycles along safe bike lanes to reach school on time. Above our heads, a sleek electric sky-train glides quietly between tall buildings. Meanwhile, big yellow school buses pick up younger kids near the park gate. Every vehicle has an important job!",
                "translationVi": "Hãy nhìn xem mọi người di chuyển qua thị trấn nhộn nhịp thế nào nhé! Nhiều học sinh đạp những chiếc xe đạp sáng màu theo làn đường an toàn để tới trường đúng giờ. Phía trên đầu chúng ta, đoàn tàu điện trên cao lướt êm giữa các tòa nhà cao tầng. Trong khi đó, những chiếc xe buýt trường học màu vàng lớn đón các bé nhỏ gần cổng công viên. Mỗi phương tiện đều có nhiệm vụ thật quan trọng!",
                "glossary": {
                    "vehicle": { "phonetic": "/ˈviːəkəl/", "partOfSpeech": "noun", "meaningVi": "phương tiện giao thông", "explanationVi": "Xe cộ hoặc tàu thuyền dùng để chở người và hàng hóa.", "exampleEn": "Bicycles are clean vehicles for kids.", "exampleVi": "Xe đạp là phương tiện sạch cho trẻ em." },
                    "lane": { "phonetic": "/leɪn/", "partOfSpeech": "noun", "meaningVi": "làn đường", "explanationVi": "Phần đường chia riêng cho xe đạp, ô tô hoặc người đi bộ.", "exampleEn": "Always stay inside the bike lane.", "exampleVi": "Luôn đi đúng trong làn đường xe đạp." },
                    "glide": { "phonetic": "/ɡlaɪd/", "partOfSpeech": "verb", "meaningVi": "lướt nhẹ, trượt êm", "explanationVi": "Di chuyển mượt mà và ít tiếng ồn.", "exampleEn": "The sky-train glides above the street.", "exampleVi": "Tàu trên cao lướt êm phía trên con phố." },
                    "electric": { "phonetic": "/ɪˈlektrɪk/", "partOfSpeech": "adjective", "meaningVi": "chạy bằng điện", "explanationVi": "Hoạt động bằng năng lượng điện sạch thay vì xăng dầu.", "exampleEn": "Electric trains keep the air fresh.", "exampleVi": "Tàu điện giúp bầu không khí trong lành." },
                    "on time": { "phonetic": "/ɒn taɪm/", "partOfSpeech": "phrase", "meaningVi": "đúng giờ", "explanationVi": "Đến nơi chính xác vào thời gian quy định, không trễ.", "exampleEn": "We arrive at school on time.", "exampleVi": "Chúng mình đến trường đúng giờ." }
                },
                "questions": [
                    {
                        "question": "Where do many students ride their bicycles?",
                        "options": ["Inside classrooms", "Along safe bike lanes", "On the river", "Across rooftops"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc viết: 'ride bright bicycles along safe bike lanes'."
                    },
                    {
                        "question": "What glides quietly above the busy street?",
                        "options": ["A yellow school bus", "An electric sky-train", "A big ship", "A brown donkey"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn văn mô tả: 'Above our heads, a sleek electric sky-train glides quietly'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-7".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Four Colorful Seasons in My Country".into(),
            title_vi: "Bốn mùa rực rỡ sắc màu trên Quê hương em".into(),
            cefr: "A1".into(),
            topic: "Seasons & Nature".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "Nature paints the year with four wonderful seasons! In spring, warm rain wakes up pink peach blossoms and tender green leaves. Summer brings bright sunshine, juicy watermelons, and fun beach trips. Cool autumn arrives with golden leaves and gentle breezes for flying kites. Finally, winter invites cozy scarves and warm bowls of soup at home!",
                "translationVi": "Thiên nhiên tô điểm cho cả năm bằng bốn mùa kỳ diệu! Vào mùa xuân, những cơn mưa ấm đánh thức hoa đào hồng thắm và chồi non xanh biếc. Mùa hè mang ánh nắng rực rỡ, dưa hấu mọng nước và những chuyến đi biển vui nhộn. Mùa thu mát mẻ đến cùng lá vàng và làn gió nhẹ để thả diều. Cuối cùng, mùa đông gợi nhớ những chiếc khăn quàng ấm áp và tô canh nóng hổi ở nhà!",
                "glossary": {
                    "season": { "phonetic": "/ˈsiːzən/", "partOfSpeech": "noun", "meaningVi": "mùa trong năm", "explanationVi": "Khoảng thời gian thời tiết đặc trưng: xuân, hạ, thu, đông.", "exampleEn": "Spring is a lovely season in Vietnam.", "exampleVi": "Mùa xuân là một mùa rất đẹp ở Việt Nam." },
                    "blossom": { "phonetic": "/ˈblɒsəm/", "partOfSpeech": "noun", "meaningVi": "hoa nở trên cành", "explanationVi": "Những bông hoa nở rộ trên cây ăn quả hoặc cây cảnh ngày Tết.", "exampleEn": "Pink peach blossoms bloom in spring.", "exampleVi": "Hoa đào hồng nở rộ vào mùa xuân." },
                    "breeze": { "phonetic": "/briːz/", "partOfSpeech": "noun", "meaningVi": "làn gió nhẹ mát", "explanationVi": "Gió thổi nhè nhẹ dễ chịu vào mùa thu hoặc chiều hè.", "exampleEn": "A cool breeze blows across the park.", "exampleVi": "Một làn gió mát thổi qua công viên." },
                    "cozy": { "phonetic": "/ˈkoʊzi/", "partOfSpeech": "adjective", "meaningVi": "ấm cúng, dễ chịu", "explanationVi": "Cảm giác ấm áp, an toàn và thoải mái.", "exampleEn": "Our home feels cozy in winter.", "exampleVi": "Ngôi nhà thật ấm cúng vào mùa đông." },
                    "juicy": { "phonetic": "/ˈdʒuːsi/", "partOfSpeech": "adjective", "meaningVi": "mọng nước", "explanationVi": "Trái cây chứa nhiều nước ngọt mát.", "exampleEn": "Watermelons are sweet and juicy.", "exampleVi": "Dưa hấu vừa ngọt vừa mọng nước." }
                },
                "questions": [
                    {
                        "question": "Which season brings warm rain and pink peach blossoms?",
                        "options": ["Winter", "Autumn", "Spring", "Summer"],
                        "correctIndex": 2,
                        "explanationVi": "Câu văn nêu: 'In spring, warm rain wakes up pink peach blossoms'."
                    },
                    {
                        "question": "What do gentle autumn breezes help children do?",
                        "options": ["Wear cozy scarves", "Fly kites", "Eat ice snowmen", "Sleep all day"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc viết: 'gentle breezes for flying kites' (thả diều)."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-write-5".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "My Happy Birthday Party".into(),
            title_vi: "Viết 4–5 câu về Bữa tiệc Sinh nhật vui vẻ".into(),
            cefr: "A1".into(),
            topic: "Birthday & Friends".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "promptEn": "Write 4 to 5 sentences about your birthday party or dream birthday. Tell who comes, what cake or fruit you share, and what gift makes you smile.",
                "promptVi": "Con hãy viết 4–5 câu kể về bữa tiệc sinh nhật của mình: ai đến dự, có bánh kem/trái cây gì và món quà nào khiến con vui nhất.",
                "wordBank": ["birthday", "cake", "candles", "balloons", "friends", "sing", "present", "smile"],
                "starterTemplate": "My birthday party is in June with my best friends. Mom bakes a sweet strawberry cake with ten bright candles. We sing happy songs and open lovely presents!",
                "minWords": 18,
                "maxWords": 75
            }),
        },
        LessonRecord {
            id: "c1-write-6".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "How I Help My Parents at Home".into(),
            title_vi: "Viết 4–5 câu kể Việc nhà con giúp Bố Mẹ".into(),
            cefr: "A1".into(),
            topic: "Family Chores".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "promptEn": "Write 4 to 5 sentences about simple chores you do at home to help Mom and Dad (cleaning your desk, watering flowers, or setting bowls on the table).",
                "promptVi": "Viết 4–5 câu kể những việc con thường giúp bố mẹ ở nhà (dọn bàn học, tưới cây, dọn bát đũa...) và cảm xúc của cả nhà nhé.",
                "wordBank": ["help", "clean", "water", "plants", "desk", "kitchen", "neatly", "proud"],
                "starterTemplate": "After school, I always put my notebooks neatly on the desk. Every evening, I water our green balcony plants and help Mom wipe the table. My parents feel very proud!",
                "minWords": 18,
                "maxWords": 80
            }),
        },
        LessonRecord {
            id: "c1-roleplay-6".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Welcoming a New Transfer Classmate".into(),
            title_vi: "Làm quen & Giúp đỡ bạn mới chuyển đến lớp".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "School Friendship".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Shy New Classmate (Tom)",
                "voiceRole": "kid_friendly",
                "openingEn": "Hi... today is my first day at this primary school, and I feel a little shy! Can I sit next to you in class?",
                "openingVi": "Chào bạn... hôm nay là ngày đầu tiên mình học ở trường tiểu học này, mình hơi ngại một chút! Mình ngồi cạnh bạn trong lớp được không?",
                "goals": [
                    "Mời bạn ngồi cùng và giới thiệu tên mình",
                    "Hỏi thăm môn học hoặc đồ chơi bạn ấy thích",
                    "Rủ bạn ra sân chơi giờ ra chơi và khích lệ bạn"
                ],
                "starterHints": [
                    { "en": "Yes, please sit here! My name is An. Nice to meet you!", "vi": "Được chứ, ngồi đây đi bạn! Tên mình là An. Rất vui được gặp bạn!" },
                    { "en": "Welcome to our class! What is your favorite subject?", "vi": "Chào mừng đến lớp tụi mình! Bạn thích môn học nào nhất?" }
                ]
            }),
        },
        LessonRecord {
            id: "c1-roleplay-7".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Sharing & Trading Toys Kindly with a Friend".into(),
            title_vi: "Chia sẻ & Chơi đồ chơi vui vẻ cùng bạn".into(),
            cefr: "A1".into(),
            topic: "Sharing & Manners".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Playful Classmate (Lily)",
                "voiceRole": "kid_friendly",
                "openingEn": "Look at this cool green dinosaur and my shiny race car! Would you like to play with one of my toys together?",
                "openingVi": "Nhìn chú khủng long xanh ngầu này và chiếc xe đua lấp lánh của mình này! Bạn có muốn cùng chơi một món với mình không?",
                "goals": [
                    "Chọn món đồ chơi muốn chơi và hỏi mượn lịch sự",
                    "Đề nghị chia sẻ đồ chơi hoặc sách truyện của con",
                    "Nói cảm ơn và hẹn ngày mai chơi tiếp"
                ],
                "starterHints": [
                    { "en": "Yes, please! May I play with the shiny race car?", "vi": "Có chứ! Mình chơi chiếc xe đua lấp lánh được không?" },
                    { "en": "Sure! You can play with my wooden robot too.", "vi": "Chắc chắn rồi! Bạn cũng có thể chơi chú rô-bốt gỗ của mình nhé." }
                ]
            }),
        },
        LessonRecord {
            id: "c1-listen-8".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Space Adventure & Shining Planets".into(),
            title_vi: "Phiêu lưu Vũ trụ & Các Hành tinh lấp lánh".into(),
            cefr: "A1".into(),
            topic: "Space & Planets".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "script": "Welcome aboard our silver rocket! Tonight we fly past the glowing Moon to visit our solar system. Look at Mars—people call it the Red Planet because of its rusty dust. Next door, Earth looks like a bright blue marble full of oceans and green forests!",
                "translationVi": "Chào mừng các bạn lên con tàu vũ trụ màu bạc! Tối nay chúng mình bay ngang qua Mặt Trăng tỏa sáng để thăm hệ Mặt Trời. Hãy nhìn Sao Hỏa kìa — mọi người gọi nó là Hành tinh Đỏ vì lớp bụi rỉ sét. Ngay bên cạnh, Trái Đất trông như viên bi xanh dương rực rỡ đầy đại dương và rừng xanh!",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "Why is Mars called the Red Planet?",
                        "options": ["Because of hot oceans", "Because of its rusty dust", "Because it has red trees", "Because it is huge"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe giải thích: 'people call it the Red Planet because of its rusty dust'."
                    },
                    {
                        "type": "mcq",
                        "question": "What does Earth look like from the rocket?",
                        "options": ["A yellow banana", "A bright blue marble", "A silver clock", "A small rock"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn cuối mô tả: 'Earth looks like a bright blue marble'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Welcome aboard our silver ______ as we visit our solar system!",
                    "answer": "rocket",
                    "hintVi": "Tên lửa vũ trụ"
                },
                "dictation": "Earth looks like a bright blue marble."
            }),
        },
        LessonRecord {
            id: "c1-speak-7".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Phonics: Long Vowels (Magic E: a_e, i_e, o_e)".into(),
            title_vi: "Phonics: Nguyên âm dài với chữ E câm (Cake, Kite, Home)".into(),
            cefr: "A1".into(),
            topic: "Phonics & Sports".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Jake bakes a sweet grape cake for his mate.",
                        "ipa": "/dʒeɪk beɪks ə swiːt ɡreɪp keɪk fɔːr hɪz meɪt/",
                        "meaningVi": "Bạn Jake nướng một chiếc bánh nho ngọt ngào cho bạn thân.",
                        "focusTipVi": "Khi có âm 'e' câm ở cuối, âm 'a' đọc kéo dài thành /eɪ/ ('Jake, bakes, cake')."
                    },
                    {
                        "text": "Nine white kites glide high in the wide blue sky.",
                        "ipa": "/naɪn waɪt kaɪts ɡlaɪd haɪ ɪn ðə waɪd bluː skaɪ/",
                        "meaningVi": "Chín chiếc diều trắng lướt cao trên bầu trời xanh rộng lớn.",
                        "focusTipVi": "Chú ý nguyên âm đôi /aɪ/ trong 'nine, white, kites, glide, wide' và bật âm cuối /t/, /d/."
                    },
                    {
                        "text": "Hope rode her yellow bike home before five.",
                        "ipa": "/hoʊp roʊd hɜːr ˈjeloʊ baɪk hoʊm bɪˈfɔːr faɪv/",
                        "meaningVi": "Bạn Hope đạp chiếc xe đạp vàng về nhà trước năm giờ.",
                        "focusTipVi": "Phân biệt rõ /oʊ/ ('Hope, rode, home') và /aɪ/ ('bike, five')."
                    },
                    {
                        "text": "Smile and share cute stickers when we finish the game!",
                        "ipa": "/smaɪl ænd ʃeər kjuːt ˈstɪkərz wen wi ˈfɪnɪʃ ðə ɡeɪm/",
                        "meaningVi": "Cười thật tươi và chia sẻ sticker xinh xắn khi chơi xong trò chơi nhé!",
                        "focusTipVi": "Khép môi tự nhiên ở âm /m/ cuối chữ 'game'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-speak-8".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Sports Day & Dream Superheroes".into(),
            title_vi: "Ngày hội Thể thao & Ước mơ Siêu anh hùng".into(),
            cefr: "A1".into(),
            topic: "Sports & Dreams".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "I can run very fast and jump like a friendly kangaroo.",
                        "ipa": "/aɪ kæn rʌn ˈveri fɑːst ænd dʒʌmp laɪk ə ˈfrendli ˌkæŋɡəˈruː/",
                        "meaningVi": "Con có thể chạy rất nhanh và nhảy cao như chú chuột túi thân thiện.",
                        "focusTipVi": "Bật rõ âm /st/ ở 'fast' và cụm /mp/ ở 'jump'."
                    },
                    {
                        "text": "When I grow up, I want to be a brave astronaut or vet.",
                        "ipa": "/wen aɪ ɡroʊ ʌp aɪ wɒnt tuː biː ə breɪv ˈæstrənɔːt ɔːr vet/",
                        "meaningVi": "Khi lớn lên, con muốn làm phi hành gia dũng cảm hoặc bác sĩ thú y.",
                        "focusTipVi": "Luyện trọng âm chữ 'AS-tronaut' ở âm tiết đầu."
                    },
                    {
                        "text": "Cheering for our teammates makes sports day even more exciting!",
                        "ipa": "/ˈtʃɪərɪŋ fɔːr aʊər ˈtiːmmeɪts meɪks spɔːrts deɪ ˈiːvən mɔːr ɪkˈsaɪtɪŋ/",
                        "meaningVi": "Cổ vũ cho đồng đội khiến ngày hội thể thao càng thêm hứng khởi!",
                        "focusTipVi": "Bật âm /s/ ở cuối 'teammates, makes, sports'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-8".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Storytime: The Brave Little Rabbit in Green Forest".into(),
            title_vi: "Truyện tương tác: Chú Thỏ nhỏ dũng cảm trong Rừng Xanh".into(),
            cefr: "A1".into(),
            topic: "Interactive Story & Wildlife".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "passage": "One sunny afternoon, Pip the little rabbit heard tiny chirps near the crystal river. A baby bluebird had dropped its cozy nest beside a smooth stone! Even though Pip felt shy around tall forest deer, he hopped swiftly to fetch soft moss and dry twigs. Together with kind Squirrel, Pip rebuilt the safe nest high on an oak branch before twilight fell!",
                "translationVi": "Một buổi chiều đầy nắng, chú thỏ nhỏ Pip nghe thấy tiếng chiêm chiếp khe khẽ gần dòng sông trong vắt. Một chú chim xanh non đã làm rơi chiếc tổ ấm áp bên cạnh tảng đá nhẵn bóng! Dù Pip hơi nhút nhát trước những chú hươu cao lớn trong rừng, cậu vẫn nhảy thoăn thoắt đi tìm rêu mềm và cành cây khô. Cùng với bác Sóc tốt bụng, Pip đã dựng lại chiếc tổ an toàn trên cành sồi cao trước khi hoàng hôn buông xuống!",
                "glossary": {
                    "chirp": { "phonetic": "/tʃɜːrp/", "partOfSpeech": "noun", "meaningVi": "tiếng chim hót líu lo", "explanationVi": "Âm thanh nhỏ và trong trẻo của chim non.", "exampleEn": "We hear happy bird chirps every morning.", "exampleVi": "Mỗi sáng chúng mình nghe tiếng chim hót vui tai." },
                    "swiftly": { "phonetic": "/ˈswɪftli/", "partOfSpeech": "adverb", "meaningVi": "nhanh nhẹn, thoăn thoắt", "explanationVi": "Di chuyển tốc độ cao nhưng nhẹ nhàng.", "exampleEn": "The little rabbit hopped swiftly across the path.", "exampleVi": "Chú thỏ nhỏ nhảy thoăn thoắt qua lối mòn." },
                    "twig": { "phonetic": "/twɪɡ/", "partOfSpeech": "noun", "meaningVi": "cành cây nhỏ", "explanationVi": "Nhánh cây mảnh và nhỏ chim hay dùng đan tổ.", "exampleEn": "Birds collect dry twigs to build nests.", "exampleVi": "Các chú chim nhặt cành khô để làm tổ." },
                    "branch": { "phonetic": "/brɑːntʃ/", "partOfSpeech": "noun", "meaningVi": "cành cây lớn", "explanationVi": "Phần nhánh cây vươn ra từ thân cây chính.", "exampleEn": "An owl perched on the oak branch.", "exampleVi": "Một chú cú đậu trên cành cây sồi." },
                    "twilight": { "phonetic": "/ˈtwaɪlaɪt/", "partOfSpeech": "noun", "meaningVi": "lúc chạng vạng, hoàng hôn", "explanationVi": "Thời điểm ánh sáng dịu ngay sau khi Mặt Trời lặn.", "exampleEn": "Fireflies glow softly at twilight.", "exampleVi": "Đom đóm phát sáng dịu nhẹ vào lúc chạng vạng." }
                },
                "questions": [
                    {
                        "question": "Why did Pip hop swiftly to gather moss and twigs?",
                        "options": ["To make a salad", "To help rebuild a baby bluebird's nest", "To hide from rain", "To race with a deer"],
                        "correctIndex": 1,
                        "explanationVi": "Truyện kể chú thỏ Pip đi lấy rêu mềm và cành khô để cùng Sóc dựng lại tổ cho chim non."
                    },
                    {
                        "question": "Who helped Pip rebuild the nest on the oak branch?",
                        "options": ["Tall Lion", "Kind Squirrel", "Sleepy Turtle", "Blue Whale"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối ghi rõ: 'Together with kind Squirrel, Pip rebuilt the safe nest'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-write-7".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "My Dream Superhero & Helper Job".into(),
            title_vi: "Viết 4–5 câu về Siêu anh hùng hoặc Nghề mơ ước".into(),
            cefr: "A1".into(),
            topic: "Dreams & Jobs".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "promptEn": "Write 4 to 5 sentences about your dream job or superhero power! Say what you wear, how you help people or animals, and why it feels exciting.",
                "promptVi": "Con hãy viết 4–5 câu kể về nghề mơ ước hoặc siêu năng lực con muốn có: con mặc gì, giúp mọi người hay động vật thế nào và vì sao con thích nhé.",
                "wordBank": ["dream", "astronaut", "vet", "superhero", "brave", "help", "planet", "smile"],
                "starterTemplate": "My dream is to become a brave animal vet. I want to wear a clean white coat and help sick puppies feel strong again. Seeing healthy pets jump happily makes me smile!",
                "minWords": 18,
                "maxWords": 80
            }),
        },
        LessonRecord {
            id: "c1-write-8".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "Fun Sports & Outdoor Games with Friends".into(),
            title_vi: "Viết 4–5 câu về Trò chơi Vận động yêu thích".into(),
            cefr: "A1".into(),
            topic: "Sports & Playground".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "promptEn": "Write 4 to 5 sentences about your favorite sport or playground game (badminton, football, jump rope, or tag). Tell when you play and who joins your team.",
                "promptVi": "Viết 4–5 câu kể môn thể thao hoặc trò chơi sân trường con thích nhất (cầu lông, đá bóng, nhảy dây...) cùng các bạn nhé.",
                "wordBank": ["badminton", "football", "playground", "teammate", "fast", "cheer", "healthy", "fun"],
                "starterTemplate": "Every Sunday morning, I play badminton with my dad at the bright park. We pass the white shuttlecock high and cheer loudly for good shots. Playing sports keeps me strong and joyful!",
                "minWords": 18,
                "maxWords": 80
            }),
        },
        LessonRecord {
            id: "c1-roleplay-8".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Space Museum Guide & Junior Astronaut".into(),
            title_vi: "Tham quan Bảo tàng Vũ trụ cùng Hướng dẫn viên".into(),
            cefr: "A1".into(),
            topic: "Space & Curiosity".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Captain Star (Space Museum Guide)",
                "voiceRole": "kid_friendly",
                "openingEn": "Welcome to the Kid Space Museum, young explorer! Look at our giant Moon rocket and glowing planet models. Which planet or star would you like to visit first?",
                "openingVi": "Chào mừng nhà thám hiểm nhí đến Bảo tàng Vũ trụ! Hãy nhìn tên lửa Mặt Trăng khổng lồ và mô hình các hành tinh phát sáng kìa. Con muốn ghé thăm hành tinh nào trước tiên?",
                "goals": [
                    "Chào thuyền trưởng và chọn hành tinh con muốn khám phá",
                    "Hỏi một điều tò mò về Mặt Trăng, Sao Hỏa hoặc Trái Đất",
                    "Nói lời cảm ơn và tạm biệt thật lễ phép"
                ],
                "starterHints": [
                    { "en": "Hello Captain Star! I want to visit Mars because it looks bright red!", "vi": "Chào Thuyền trưởng Sao! Con muốn thăm Sao Hỏa vì nó có màu đỏ rực rỡ!" },
                    { "en": "I love Earth and the Moon! Can astronauts jump high on the Moon?", "vi": "Con thích Trái Đất và Mặt Trăng! Phi hành gia có nhảy cao trên Mặt Trăng được không ạ?" }
                ]
            }),
        },
        LessonRecord {
            id: "c1-listen-9".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Mid-Autumn Lantern Night & Mooncakes".into(),
            title_vi: "Đêm Hội Trăng Rằm & Rước Đèn Ông Sao".into(),
            cefr: "A1".into(),
            topic: "Mid-Autumn Festival".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Tonight is the bright Mid-Autumn Festival! Children walk proudly around the yard carrying five-point star lanterns and paper carp lanterns. Under the round full moon, Grandma cuts sweet mooncakes filled with lotus seeds while everyone cheers for the joyful lion dance!",
                "translationVi": "Tối nay là đêm Tết Trung Thu rực rỡ! Các bạn nhỏ hãnh diện đi quanh sân rước đèn ông sao năm cánh và đèn cá chép giấy. Dưới ánh trăng tròn, Bà cắt những chiếc bánh trung thu nhân hạt sen ngọt lịm trong tiếng reo hò đón múa lân tưng bừng!",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What lanterns do the children carry around the yard?",
                        "options": ["Snowmen", "Five-point star and paper carp lanterns", "Plastic rockets", "Wooden clocks"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nhắc đến 'five-point star lanterns and paper carp lanterns'."
                    },
                    {
                        "type": "mcq",
                        "question": "Who cuts the sweet mooncakes under the full moon?",
                        "options": ["Grandma", "The teacher", "Captain Star", "Little puppy"],
                        "correctIndex": 0,
                        "explanationVi": "Đoạn nghe nêu rõ: 'Grandma cuts sweet mooncakes filled with lotus seeds'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Everyone cheers for the joyful ______ dance under the full moon!",
                    "answer": "lion",
                    "hintVi": "Con sư tử (múa lân)"
                },
                "dictation": "Tonight is the bright Mid-Autumn Festival."
            }),
        },
        LessonRecord {
            id: "c1-listen-10".into(),
            school_level: "cap1".into(),
            skill: "listening".into(),
            title: "Save the Blue Ocean & Happy Sea Turtles".into(),
            title_vi: "Bảo vệ Đại dương Xanh & Bạn Rùa Biển".into(),
            cefr: "A1".into(),
            topic: "Ocean & Nature".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "script": "Welcome to Blue Sea Beach! Friendly green sea turtles love swimming in clear, sparkling ocean water. Let's pick up plastic bottles from the warm sand and place them in the blue recycling bin so sea animals stay healthy and free!",
                "translationVi": "Chào mừng đến Bãi Biển Xanh! Những chú rùa biển hiền lành thích bơi lội trong làn nước đại dương trong vắt lấp lánh. Hãy nhặt chai nhựa trên bãi cát ấm và bỏ vào thùng tái chế xanh dương để các bạn sinh vật biển luôn khỏe mạnh tự do nhé!",
                "recommendedSpeed": 0.85,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What should we pick up from the warm sand?",
                        "options": ["Sea turtles", "Plastic bottles", "Red starfish", "Bright shells"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe khuyên: 'pick up plastic bottles from the warm sand'."
                    },
                    {
                        "type": "mcq",
                        "question": "Where should the plastic bottles go?",
                        "options": ["Into the ocean", "Into the blue recycling bin", "Under a rock", "Inside our school bag"],
                        "correctIndex": 1,
                        "explanationVi": "Các bạn nhỏ bỏ chai nhựa vào 'the blue recycling bin'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Friendly green sea ______ love swimming in clear ocean water.",
                    "answer": "turtles",
                    "hintVi": "Những chú rùa biển"
                },
                "dictation": "Sea turtles love swimming in clear ocean water."
            }),
        },
        LessonRecord {
            id: "c1-speak-9".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Phonics Chants & Rhymes: Rhythm Practice".into(),
            title_vi: "Bài vè & Nhịp điệu Phonics (Cat–Hat, Boat–Coat)".into(),
            cefr: "Pre-A1 / A1".into(),
            topic: "Phonics Chants".into(),
            duration_minutes: 5,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "One fat cat in a tall red hat sat on a cozy mat!",
                        "ipa": "/wʌn fæt kæt ɪn ə tɔːl red hæt sæt ɒn ə ˈkoʊzi mæt/",
                        "meaningVi": "Một chú mèo mũm mĩm đội mũ đỏ cao ngồi trên tấm thảm ấm áp!",
                        "focusTipVi": "Bật rõ âm /t/ ở cuối chuỗi từ vần '-at': fat, cat, hat, sat, mat!"
                    },
                    {
                        "text": "Row a little blue boat, wear a warm yellow coat!",
                        "ipa": "/roʊ ə ˈlɪtəl bluː boʊt weər ə wɔːrm ˈjeloʊ koʊt/",
                        "meaningVi": "Chèo con thuyền nhỏ màu xanh, mặc chiếc áo khoác vàng ấm áp!",
                        "focusTipVi": "Ngân đều nguyên âm đôi /oʊ/ trong 'row, boat, coat' và bật nhẹ âm /t/."
                    },
                    {
                        "text": "Clap, clap, snap! Happy kids tap feet to the beat!",
                        "ipa": "/klæp klæp snæp ˈhæpi kɪdz tæp fiːt tuː ðə biːt/",
                        "meaningVi": "Vỗ tay, búng tay nào! Các bạn nhỏ vui vẻ gõ chân theo nhịp!",
                        "focusTipVi": "Đọc giữ nhịp điệu vui tươi và bật âm cuối /p/ ở 'clap, snap, tap'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-speak-10".into(),
            school_level: "cap1".into(),
            skill: "speaking".into(),
            title: "Daily Feelings & Kind Words".into(),
            title_vi: "Nói về Cảm xúc Hàng ngày & Lời nói Tử tế".into(),
            cefr: "A1".into(),
            topic: "Feelings & Kindness".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Today I feel excited because we learn fun new words together.",
                        "ipa": "/təˈdeɪ aɪ fiːl ɪkˈsaɪtɪd bɪˈkɒz wi lɜːrn fʌn njuː wɜːrdz təˈɡeðər/",
                        "meaningVi": "Hôm nay mình thấy hào hứng vì chúng mình cùng học các từ mới vui nhộn.",
                        "focusTipVi": "Nhấn trọng âm chữ 'ex-CI-ted' và nối nhẹ 'learn fun new words'."
                    },
                    {
                        "text": "Don't worry if it feels tricky—take a deep breath and try again!",
                        "ipa": "/doʊnt ˈwɜːri ɪf ɪt fiːlz ˈtrɪki teɪk ə diːp breθ ænd traɪ əˈɡen/",
                        "meaningVi": "Đừng lo nếu câu hơi khó — hít một hơi thật sâu và thử lại nhé!",
                        "focusTipVi": "Chú ý đặt nhẹ đầu lưỡi giữa hai răng ở âm /θ/ cuối chữ 'breath'."
                    },
                    {
                        "text": "Thank you for helping me—you are a wonderful friend!",
                        "ipa": "/θæŋk juː fɔːr ˈhelpɪŋ miː juː ɑːr ə ˈwʌndərfəl frend/",
                        "meaningVi": "Cảm ơn bạn đã giúp mình — bạn thật là một người bạn tuyệt vời!",
                        "focusTipVi": "Bật rõ âm cuối /nd/ trong 'friend'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-9".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Story Choice: The Magic Treehouse Treasure Map".into(),
            title_vi: "Truyện phiêu lưu: Bản đồ Kho báu Nhà Cây Phép thuật".into(),
            cefr: "A1".into(),
            topic: "Adventure Story".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "passage": "Mina and Leo climbed into their wooden treehouse and discovered a rolled parchment map! Two paths led forward: Path A crossed a giggling brook by stepping stones toward a rainbow cave, while Path B followed glowing fireflies to a crystal library. Choosing teamwork, Mina checked her compass and picked Path B first. Inside the crystal library waited golden storybooks and shiny star stickers for clever readers!",
                "translationVi": "Mina và Leo trèo lên ngôi nhà gỗ trên cây và phát hiện một tấm bản đồ cuộn bằng giấy da! Có hai lối đi phía trước: Lối A băng qua con suối róc rách trên những phiến đá bước tới hang cầu vồng, còn Lối B đi theo đom đóm phát sáng tới thư viện pha lê. Chọn tinh thần đồng đội, Mina xem la bàn và đi Lối B trước. Bên trong thư viện pha lê có những quyển sách truyện vàng óng và sticker ngôi sao lấp lánh dành tặng bạn đọc thông minh!",
                "glossary": {
                    "discover": { "phonetic": "/dɪˈskʌvər/", "partOfSpeech": "verb", "meaningVi": "khám phá, phát hiện ra", "explanationVi": "Tìm thấy điều mới mẻ hoặc bí mật thú vị.", "exampleEn": "They discover a secret map inside the box.", "exampleVi": "Các bạn ấy phát hiện một tấm bản đồ bí mật trong hộp." },
                    "brook": { "phonetic": "/brʊk/", "partOfSpeech": "noun", "meaningVi": "con suối nhỏ", "explanationVi": "Dòng nước chảy nhỏ và trong vắt trong rừng.", "exampleEn": "Clear water flows in the forest brook.", "exampleVi": "Nước trong vắt chảy qua con suối nhỏ trong rừng." },
                    "firefly": { "phonetic": "/ˈfaɪərflaɪ/", "partOfSpeech": "noun", "meaningVi": "con đom đóm", "explanationVi": "Loài bọ nhỏ có thể phát ánh sáng xanh vàng vào ban đêm.", "exampleEn": "Fireflies glow softly beside the treehouse.", "exampleVi": "Đom đóm phát sáng dịu nhẹ cạnh ngôi nhà trên cây." },
                    "compass": { "phonetic": "/ˈkʌmpəs/", "partOfSpeech": "noun", "meaningVi": "chiếc la bàn", "explanationVi": "Dụng cụ có kim từ chỉ hướng Bắc–Nam–Đông–Tây.", "exampleEn": "Mina checks her compass before walking.", "exampleVi": "Mina kiểm tra la bàn trước khi bước đi." },
                    "treasure": { "phonetic": "/ˈtreʒər/", "partOfSpeech": "noun", "meaningVi": "kho báu", "explanationVi": "Những món đồ quý giá được cất giữ cẩn thận.", "exampleEn": "Good books are the best treasure!", "exampleVi": "Những quyển sách hay chính là kho báu tuyệt nhất!" }
                },
                "questions": [
                    {
                        "question": "Which creature lights the way along Path B?",
                        "options": ["Sleepy frogs", "Glowing fireflies", "Fast sharks", "Tall giraffes"],
                        "correctIndex": 1,
                        "explanationVi": "Truyện viết: 'Path B followed glowing fireflies to a crystal library'."
                    },
                    {
                        "question": "What waited inside the crystal library?",
                        "options": ["Muddy boots", "Golden storybooks and shiny star stickers", "Sour lemons", "Raincoats"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối kể bên trong có 'golden storybooks and shiny star stickers'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-read-10".into(),
            school_level: "cap1".into(),
            skill: "reading".into(),
            title: "Ocean Friends: Dolphins & Clean Beaches".into(),
            title_vi: "Bạn Cá Heo Thông Minh & Bãi Biển Sạch Đẹp".into(),
            cefr: "A1".into(),
            topic: "Ocean & Wildlife".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "passage": "Dolphins are joyful ocean swimmers that talk with clicks and whistles! They leap smoothly above silver waves and love swimming in family pods. Sadly, floating plastic bags look just like tasty jellyfish to sea turtles. When kids bring reusable cloth bags and clean beaches with parents, our ocean stays bright, safe, and full of happy dolphins!",
                "translationVi": "Cá heo là những vận động viên bơi lội vui vẻ dưới đại dương, giao tiếp bằng tiếng lách tách và tiếng huýt sáo! Chúng nhảy vút lên khỏi những con sóng bạc và thích bơi theo đàn gia đình. Tiếc là túi ni-lông trôi nổi trông giống hệt sứa biển ngon lành trong mắt rùa biển. Khi các bạn nhỏ mang túi vải tái sử dụng và dọn sạch bãi biển cùng bố mẹ, đại dương luôn tươi sáng, an toàn và đầy ắp cá heo vui vẻ!",
                "glossary": {
                    "dolphin": { "phonetic": "/ˈdɒlfɪn/", "partOfSpeech": "noun", "meaningVi": "cá heo", "explanationVi": "Loài thú biển rất thông minh, hiền lành và thân thiện với con người.", "exampleEn": "A friendly dolphin leaps above the waves.", "exampleVi": "Một chú cá heo thân thiện nhảy lên khỏi mặt sóng." },
                    "whistle": { "phonetic": "/ˈwɪsəl/", "partOfSpeech": "noun", "meaningVi": "tiếng huýt sáo", "explanationVi": "Âm thanh cao và vang cá heo dùng gọi nhau dưới nước.", "exampleEn": "Dolphins communicate with cheerful whistles.", "exampleVi": "Cá heo giao tiếp bằng những tiếng huýt vui tai." },
                    "pod": { "phonetic": "/pɒd/", "partOfSpeech": "noun", "meaningVi": "đàn (cá heo/cá voi)", "explanationVi": "Nhóm gia đình cá heo bơi cùng nhau ngoài biển.", "exampleEn": "The dolphin pod swims together safely.", "exampleVi": "Đàn cá heo cùng bơi an toàn bên nhau." },
                    "reusable": { "phonetic": "/ˌriːˈjuːzəbəl/", "partOfSpeech": "adjective", "meaningVi": "có thể tái sử dụng nhiều lần", "explanationVi": "Đồ dùng bền đẹp dùng lại được thay vì vứt đi sau 1 lần.", "exampleEn": "We carry a reusable bottle to school.", "exampleVi": "Mình mang bình nước tái sử dụng đến trường." }
                },
                "questions": [
                    {
                        "question": "How do dolphins communicate underwater?",
                        "options": ["With clicks and whistles", "By drawing maps", "With ringing bells", "By waving hats"],
                        "correctIndex": 0,
                        "explanationVi": "Bài đọc nêu: 'talk with clicks and whistles'."
                    },
                    {
                        "question": "What everyday item helps keep beaches safe for sea turtles?",
                        "options": ["Floating plastic bags", "Reusable cloth bags", "Broken toys", "Paper confetti"],
                        "correctIndex": 1,
                        "explanationVi": "Mang túi vải tái sử dụng ('reusable cloth bags') giúp giảm rác túi ni-lông."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c1-write-9".into(),
            school_level: "cap1".into(),
            skill: "writing".into(),
            title: "My Joyful Mid-Autumn Lantern Night".into(),
            title_vi: "Viết 4–5 câu về Đêm Hội Trăng Rằm & Chiếc Đèn Lồng".into(),
            cefr: "A1".into(),
            topic: "Festivals".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "promptEn": "Write 4 to 5 sentences about your Mid-Autumn evening! Describe your lantern shape/color, delicious mooncakes, and who walks with you under the bright moon.",
                "promptVi": "Con hãy viết 4–5 câu kể về đêm Trung Thu vui nhộn: đèn lồng hình gì, màu nào, ăn bánh trung thu cùng ai dưới ánh trăng nhé.",
                "wordBank": ["lantern", "mooncake", "full moon", "bright", "star", "lion dance", "family", "joyful"],
                "starterTemplate": "On Mid-Autumn night, the round full moon shines brightly in the sky. I carry a colorful star lantern and walk happily with my sister. Afterwards, our family shares sweet mooncakes together!",
                "minWords": 18,
                "maxWords": 80
            }),
        },
        LessonRecord {
            id: "c1-roleplay-9".into(),
            school_level: "cap1".into(),
            skill: "roleplay".into(),
            title: "Sharing Feelings & Helping a Shy Friend Smile".into(),
            title_vi: "Chia sẻ Cảm xúc & Động viên Bạn Nhút Nhát".into(),
            cefr: "A1".into(),
            topic: "Feelings & Empathy".into(),
            duration_minutes: 6,
            is_custom: false,
            content: json!({
                "persona": "Kind Classmate (Ben)",
                "voiceRole": "kid_friendly",
                "openingEn": "Hi friend! You look a little thoughtful today. How are you feeling—excited, sleepy, or nervous about anything at school?",
                "openingVi": "Chào bạn! Hôm nay trông bạn hơi đăm chiêu một chút. Bạn đang cảm thấy thế nào — hào hứng, buồn ngủ hay hơi hồi hộp chuyện gì ở lớp vậy?",
                "goals": [
                    "Nói rõ cảm xúc của bản thân hôm nay bằng tiếng Anh",
                    "Chia sẻ một lý do ngắn gọn hoặc điều giúp bạn thấy vui hơn",
                    "Hỏi thăm lại cảm xúc của Ben và mời chơi cùng"
                ],
                "starterHints": [
                    { "en": "Hi Ben! I feel a bit nervous about my English reading today.", "vi": "Chào Ben! Hôm nay mình hơi hồi hộp một chút vì giờ đọc tiếng Anh." },
                    { "en": "I feel super happy today! How are you feeling, Ben?", "vi": "Hôm nay mình thấy cực kỳ vui! Còn bạn thấy sao, Ben?" }
                ]
            }),
        },

        // ======================== CAP 2 (THCS, LOP 6-9) ========================"#,Target:"#,Target:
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
            id: "c2-listen-3".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Healthy Screen Time & Better Sleep".into(),
            title_vi: "Thói quen dùng màn hình lành mạnh & Ngủ ngon".into(),
            cefr: "A2 / B1".into(),
            topic: "Health & Lifestyle".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "script": "Hello students! Did you know that looking at bright phone screens right before bed tricks your brain into staying awake? School nurses recommend turning off notifications at least forty-five minutes before sleeping. Instead, you can stretch gently, prepare your school bag, or read ten pages of a comic book.",
                "translationVi": "Chào các em học sinh! Các em có biết việc nhìn màn hình điện thoại sáng ngay trước khi ngủ sẽ đánh lừa bộ não tiếp tục tỉnh táo không? Nhân viên y tế trường khuyên nên tắt thông báo ít nhất 45 phút trước giờ ngủ. Thay vào đó, các em có thể giãn cơ nhẹ, soạn cặp sách hoặc đọc mười trang truyện tranh.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "How long before sleep should students turn off phone notifications?",
                        "options": ["10 minutes", "30 minutes", "At least 45 minutes", "Two hours"],
                        "correctIndex": 2,
                        "explanationVi": "Bản tin khuyên: 'at least forty-five minutes before sleeping'."
                    },
                    {
                        "type": "mcq",
                        "question": "Which relaxing activity is suggested before bed?",
                        "options": ["Playing loud online games", "Reading ten pages of a comic book", "Drinking coffee", "Checking social media"],
                        "correctIndex": 1,
                        "explanationVi": "Người nói gợi ý: 'read ten pages of a comic book' (đọc 10 trang truyện tranh)."
                    }
                ],
                "fillBlank": {
                    "sentence": "School nurses recommend turning off ______ at least forty-five minutes before sleeping.",
                    "answer": "notifications",
                    "hintVi": "Các thông báo trên điện thoại (số nhiều)"
                },
                "dictation": "Instead, you can stretch gently or prepare your school bag."
            }),
        },
        LessonRecord {
            id: "c2-listen-4".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Lantern Night in Hoi An Ancient Town".into(),
            title_vi: "Đêm hoa đăng ở Phố cổ Hội An".into(),
            cefr: "B1".into(),
            topic: "Travel & Culture".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "script": "Welcome to Hoi An Ancient Town! Every month on the fourteenth lunar night, locals switch off electric street lamps and light hundreds of silk lanterns along the Thu Bon River. Visitors often rent wooden boats, release paper flower lanterns for good luck, and taste local pancakes called Banh Xeo.",
                "translationVi": "Chào mừng bạn đến Phố cổ Hội An! Hàng tháng vào đêm rằm âm lịch (mùng 14), người dân tắt đèn điện đường phố và thắp sáng hàng trăm chiếc đèn lồng lụa dọc sông Thu Bồn. Du khách thường thuê thuyền gỗ, thả đèn hoa đăng giấy cầu may và thưởng thức món bánh xèo địa phương.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "When do locals light the silk lanterns in Hoi An?",
                        "options": ["Every Sunday morning", "On the fourteenth lunar night", "Only in January", "Every Friday noon"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nêu rõ: 'Every month on the fourteenth lunar night'."
                    },
                    {
                        "type": "mcq",
                        "question": "Why do visitors release paper flower lanterns on the river?",
                        "options": ["To race boats faster", "To catch fish", "For good luck", "To dry the silk"],
                        "correctIndex": 2,
                        "explanationVi": "Câu cuối nhắc tới: 'release paper flower lanterns for good luck'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Locals switch off electric street lamps and light hundreds of silk ______.",
                    "answer": "lanterns",
                    "hintVi": "Những chiếc đèn lồng (số nhiều)"
                },
                "dictation": "Visitors often rent wooden boats along the Thu Bon River."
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
            id: "c2-speak-2".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Word Stress: Two- & Three-Syllable Words".into(),
            title_vi: "Trọng âm chuẩn trong từ 2 & 3 âm tiết".into(),
            cefr: "A2 / B1".into(),
            topic: "Pronunciation Stress".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Our science club recycles paper and plastic bottles.",
                        "ipa": "/ˈaʊər ˈsaɪəns klʌb ˌriːˈsaɪkəlz ˈpeɪpər ænd ˈplæstɪk ˈbɒtəlz/",
                        "meaningVi": "Câu lạc bộ khoa học của chúng mình tái chế giấy và chai nhựa.",
                        "focusTipVi": "Nhấn trọng âm ở âm tiết 2 trong 're-CY-cles', âm tiết 1 ở 'SCI-ence' và 'PLAS-tic'."
                    },
                    {
                        "text": "Excuse me, is the history museum opposite the library?",
                        "ipa": "/ɪkˈskjuːz miː, ɪz ðə ˈhɪstəri mjuːˈziːəm ˈɒpəzɪt ðə ˈlaɪbreri/",
                        "meaningVi": "Xin lỗi, bảo tàng lịch sử có nằm đối diện thư viện không ạ?",
                        "focusTipVi": "'mu-SE-um' nhấn âm 2 (/ˈziː/), còn 'OP-po-site' và 'LI-brar-y' nhấn âm 1!"
                    },
                    {
                        "text": "The traditional festival brings delicious dishes and folk games.",
                        "ipa": "/ðə trəˈdɪʃənəl ˈfestɪvəl brɪŋz dɪˈlɪʃəs ˈdɪʃɪz ænd foʊk ɡeɪmz/",
                        "meaningVi": "Lễ hội truyền thống mang đến các món ngon và trò chơi dân gian.",
                        "focusTipVi": "Từ đuôi '-tion'/'-tional' như 'tra-DI-tional' luôn nhấn ngay trước âm tiết đó."
                    },
                    {
                        "text": "Good directions help tourists travel safely around the city.",
                        "ipa": "/ɡʊd daɪˈrekʃənz help ˈtʊərɪsts ˈtrævəl ˈseɪfli əˈraʊnd ðə ˈsɪti/",
                        "meaningVi": "Chỉ dẫn rõ ràng giúp du khách đi lại an toàn quanh thành phố.",
                        "focusTipVi": "Nhấn mạnh 'di-REC-tions' (âm 2) và nối nhẹ 'around the'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-speak-3".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Pronouncing '-ed' Endings & Tag Questions".into(),
            title_vi: "Phát âm đuôi '-ed' & Ngữ điệu Câu hỏi đuôi".into(),
            cefr: "A2 / B1".into(),
            topic: "Grammar in Speaking".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "We planted twenty trees and cleaned the school yard yesterday.",
                        "ipa": "/wiː ˈplæntɪd ˈtwenti triːz ænd kliːnd ðə skuːl jɑːrd ˈjestərdeɪ/",
                        "meaningVi": "Hôm qua chúng mình đã trồng hai mươi cây xanh và dọn sân trường.",
                        "focusTipVi": "'planted' bật âm /ɪd/ vì tận cùng /t/; 'cleaned' đọc êm bằng /d/ (không tách thành 'clin-đợt'!)."
                    },
                    {
                        "text": "Everyone watched the robot race and clapped loudly.",
                        "ipa": "/ˈevriwʌn wɒtʃt ðə ˈroʊbɒt reɪs ænd klæpt ˈlaʊdli/",
                        "meaningVi": "Mọi người xem cuộc đua rô-bốt và vỗ tay thật lớn.",
                        "focusTipVi": "'watched' và 'clapped' có âm cuối vô thanh nên '-ed' phát âm gọn là /t/."
                    },
                    {
                        "text": "You visited Hoi An last summer, didn't you?",
                        "ipa": "/juː ˈvɪzɪtɪd hɔɪ ɑːn lɑːst ˈsʌmər, ˈdɪdənt juː/",
                        "meaningVi": "Mùa hè năm ngoái bạn đã thăm Hội An đúng không?",
                        "focusTipVi": "Lên giọng nhẹ ở 'didn't you?' khi thực sự muốn hỏi xác nhận thông tin!"
                    },
                    {
                        "text": "Saving electricity is easier than we thought, isn't it?",
                        "ipa": "/ˈseɪvɪŋ ɪˌlekˈtrɪsəti ɪz ˈiːziər ðæn wiː θɔːt, ˈɪzənt ɪt/",
                        "meaningVi": "Tiết kiệm điện dễ hơn chúng ta nghĩ, phải không nào?",
                        "focusTipVi": "Xuống giọng nhẹ ở 'isn't it?' khi tin bạn đồng tình với mình."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-speak-4".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Connected Speech & Inviting Friends".into(),
            title_vi: "Nối âm tự nhiên khi rủ bạn tham gia CLB".into(),
            cefr: "B1".into(),
            topic: "Social Communication".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Would you like to join our English drama club this afternoon?",
                        "ipa": "/wʊd juː laɪk tə dʒɔɪn ˈaʊər ˈɪŋɡlɪʃ ˈdrɑːmə klʌb ðɪs ˌɑːftərˈnuːn/",
                        "meaningVi": "Chiều nay bạn có muốn tham gia CLB kịch tiếng Anh cùng tụi mình không?",
                        "focusTipVi": "Nói tự nhiên nối 'Would you' (/wʊdʒu/) và giảm nhẹ 'to' thành /tə/."
                    },
                    {
                        "text": "That sounds awesome! What time does it start and end?",
                        "ipa": "/ðæt saʊndz ˈɔːsəm! wɒt taɪm dʌz ɪt stɑːrt ænd end/",
                        "meaningVi": "Nghe tuyệt đấy! Mấy giờ bắt đầu và kết thúc vậy?",
                        "focusTipVi": "Nối 'sounds awesome' (/saʊndz‿ˈɔːsəm/) và 'does it' (/dʌz‿ɪt/) mượt mà."
                    },
                    {
                        "text": "Why don't we cycle to the sports center together?",
                        "ipa": "/waɪ doʊnt wiː ˈsaɪkəl tə ðə spɔːrts ˈsentər təˈɡeðər/",
                        "meaningVi": "Sao chúng mình không đạp xe tới trung tâm thể thao cùng nhau nhỉ?",
                        "focusTipVi": "Âm nhấn chính rơi vào 'cycle' và 'sports center'."
                    },
                    {
                        "text": "Let me turn off the lights before we leave the classroom.",
                        "ipa": "/let miː tɜːrn ɒf ðə laɪts bɪˈfɔːr wiː liːv ðə ˈklɑːsruːm/",
                        "meaningVi": "Để mình tắt đèn trước khi cả nhóm rời lớp học nhé.",
                        "focusTipVi": "Nối cụm động từ 'turn off' (/tɜːrn‿ɒf/) như một khối nhịp điệu liền nhau."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-2".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Lantern Night & Traditional Vietnamese Festivals".into(),
            title_vi: "Đêm hoa đăng & Lễ hội truyền thống Việt Nam".into(),
            cefr: "A2 / B1".into(),
            topic: "Culture & Festivals".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "Traditional festivals connect young Vietnamese generations to their cultural roots. During Mid-Autumn Festival, neighborhoods organize lion dances while children parade with star-shaped lanterns and share mooncakes. Similarly, at the Hung Kings' Temple Festival in Phu Tho, families gather respectfully to prepare traditional rice cakes and celebrate national heritage.",
                "translationVi": "Các lễ hội truyền thống kết nối thế hệ trẻ Việt Nam với cội nguồn văn hóa. Vào dịp Tết Trung Thu, các khu phố tổ chức múa lân trong khi thiếu nhi rước đèn ông sao và chia sẻ bánh trung thu. Tương tự, tại Lễ hội Đền Hùng ở Phú Thọ, nhiều gia đình cùng tụ họp trang nghiêm làm bánh chưng bánh giầy truyền thống và tôn vinh di sản dân tộc.",
                "glossary": {
                    "generation": { "phonetic": "/ˌdʒenəˈreɪʃən/", "partOfSpeech": "noun", "meaningVi": "thế hệ", "explanationVi": "Tất cả những người sinh ra trong cùng một giai đoạn thời gian (ông bà, bố mẹ, con cái).", "exampleEn": "Festivals pass traditions from generation to generation.", "exampleVi": "Lễ hội truyền lại truyền thống từ thế hệ này sang thế hệ khác." },
                    "cultural roots": { "phonetic": "/ˈkʌltʃərəl ruːts/", "partOfSpeech": "noun phrase", "meaningVi": "cội nguồn văn hóa", "explanationVi": "Nguồn gốc truyền thống, bản sắc lịch sử của dân tộc.", "exampleEn": "Learning folk songs keeps us close to our cultural roots.", "exampleVi": "Học dân ca giúp ta gắn bó với cội nguồn văn hóa." },
                    "organize": { "phonetic": "/ˈɔːrɡənaɪz/", "partOfSpeech": "verb", "meaningVi": "tổ chức, sắp xếp", "explanationVi": "Lên kế hoạch và điều phối một sự kiện hay hoạt động.", "exampleEn": "Students organize an eco-fair every spring.", "exampleVi": "Học sinh tổ chức hội chợ xanh vào mỗi mùa xuân." },
                    "respectfully": { "phonetic": "/rɪˈspektfəli/", "partOfSpeech": "adverb", "meaningVi": "một cách tôn kính, trang nghiêm", "explanationVi": "Thể hiện thái độ lễ phép, biết ơn đối với người lớn hoặc tổ tiên.", "exampleEn": "We bow respectfully before the temple.", "exampleVi": "Chúng em cúi chào trang nghiêm trước ngôi đền." },
                    "heritage": { "phonetic": "/ˈherɪtɪdʒ/", "partOfSpeech": "noun", "meaningVi": "di sản", "explanationVi": "Những giá trị lịch sử, văn hóa quý giá được lưu giữ qua nhiều thế hệ.", "exampleEn": "Hoi An Ancient Town is a famous world heritage site.", "exampleVi": "Phố cổ Hội An là di sản thế giới nổi tiếng." }
                },
                "questions": [
                    {
                        "question": "What do children carry during the Mid-Autumn parade?",
                        "options": ["Wooden boats", "Star-shaped lanterns", "Plastic bottles", "Science posters"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn văn viết: 'children parade with star-shaped lanterns'."
                    },
                    {
                        "question": "Why are traditional festivals important for young people?",
                        "options": ["They cancel all exams", "They connect youth to cultural roots and heritage", "They only sell sweet drinks", "They teach computer coding"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu tiên nhấn mạnh: 'connect young Vietnamese generations to their cultural roots'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-3".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Smart Ways to Travel Green Around the City".into(),
            title_vi: "Cách di chuyển xanh thông minh trong thành phố".into(),
            cefr: "A2 / B1".into(),
            topic: "Green Transport".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "Every morning, busy streets face heavy traffic and exhaust fumes from thousands of private motorbikes. To improve urban air quality, many secondary students now commute by bicycle or electric public buses. Besides lowering carbon emissions, cycling for twenty minutes a day strengthens leg muscles and leaves commuters feeling refreshed before first period.",
                "translationVi": "Mỗi buổi sáng, nhiều tuyến phố đông đúc phải đối mặt với ùn tắc và khói thải từ hàng nghìn xe máy cá nhân. Để cải thiện chất lượng không khí đô thị, nhiều học sinh THCS hiện nay đi học bằng xe đạp hoặc xe buýt điện công cộng. Bên cạnh việc giảm khí thải carbon, đạp xe 20 phút mỗi ngày giúp cơ chân khỏe hơn và mang lại tinh thần sảng khoái trước tiết học đầu tiên.",
                "glossary": {
                    "exhaust fumes": { "phonetic": "/ɪɡˈzɔːst fjuːmz/", "partOfSpeech": "noun phrase", "meaningVi": "khí thải xe cộ", "explanationVi": "Khói bụi độc hại thoát ra từ ống xả động cơ xăng dầu.", "exampleEn": "Electric buses produce no exhaust fumes.", "exampleVi": "Xe buýt điện không tạo ra khói thải." },
                    "commute": { "phonetic": "/kəˈmjuːt/", "partOfSpeech": "verb", "meaningVi": "đi lại hằng ngày (đến trường/cơ quan)", "explanationVi": "Quãng đường di chuyển thường xuyên từ nhà đến nơi học hoặc làm việc.", "exampleEn": "Lan commutes to school by bike.", "exampleVi": "Lan đi học hằng ngày bằng xe đạp." },
                    "emissions": { "phonetic": "/ɪˈmɪʃənz/", "partOfSpeech": "noun", "meaningVi": "lượng khí phát thải", "explanationVi": "Khí gas hoặc chất thải phát tán vào không khí.", "exampleEn": "Public transport helps reduce carbon emissions.", "exampleVi": "Giao thông công cộng giúp giảm phát thải carbon." },
                    "strengthen": { "phonetic": "/ˈstreŋθən/", "partOfSpeech": "verb", "meaningVi": "tăng cường, làm khỏe thêm", "explanationVi": "Giúp cơ thể, kỹ năng hoặc mối quan hệ trở nên vững chắc hơn.", "exampleEn": "Daily swimming strengthens your heart and lungs.", "exampleVi": "Bơi lội mỗi ngày giúp tim phổi khỏe hơn." },
                    "refreshed": { "phonetic": "/rɪˈfreʃt/", "partOfSpeech": "adjective", "meaningVi": "tỉnh táo, sảng khoái", "explanationVi": "Cảm thấy đầy năng lượng và dễ chịu trở lại.", "exampleEn": "A morning walk leaves me feeling refreshed.", "exampleVi": "Đi bộ buổi sáng khiến mình thấy sảng khoái." }
                },
                "questions": [
                    {
                        "question": "How do many secondary students commute to reduce urban air pollution?",
                        "options": ["By private motorbikes", "By bicycle or electric public buses", "By airplanes", "By diesel trucks"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc nêu: 'commute by bicycle or electric public buses'."
                    },
                    {
                        "question": "What physical benefit does 20-minute daily cycling bring?",
                        "options": ["It lengthens homework time", "It strengthens leg muscles", "It causes heavy traffic", "It increases fuel bills"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn cuối viết: 'strengthens leg muscles and leaves commuters feeling refreshed'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-4".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Inside Our School Robotics & Makers Club".into(),
            title_vi: "Khám phá Câu lạc bộ Robotics & Sáng tạo".into(),
            cefr: "B1".into(),
            topic: "STEM & Clubs".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "When the afternoon bell rings, our school STEM lab turns into a lively workshop. Teams of eighth graders assemble small line-following robots using recycled cardboard frames and ultrasonic sensors. Last semester, one team programmed an automated plant-watering system for the biology garden. Through trial and error, club members discover that mistakes are actually clues leading to smarter designs.",
                "translationVi": "Khi tiếng trống tan học buổi chiều vang lên, phòng STEM của trường biến thành một xưởng chế tạo sôi động. Các nhóm học sinh lớp 8 lắp ráp những chú rô-bốt dò đường nhỏ từ khung bìa các-tông tái chế và cảm biến siêu âm. Học kỳ trước, một đội đã lập trình thành công hệ thống tưới cây tự động cho vườn sinh học. Qua quá trình thử nghiệm và sửa sai, thành viên CLB nhận ra lỗi sai chính là manh mối dẫn tới thiết kế thông minh hơn.",
                "glossary": {
                    "assemble": { "phonetic": "/əˈsembəl/", "partOfSpeech": "verb", "meaningVi": "lắp ráp", "explanationVi": "Ghép các linh kiện, bộ phận rời lại thành sản phẩm hoàn chỉnh.", "exampleEn": "Students assemble solar car kits in pairs.", "exampleVi": "Học sinh lắp ráp bộ mô hình xe năng lượng mặt trời theo cặp." },
                    "sensor": { "phonetic": "/ˈsensər/", "partOfSpeech": "noun", "meaningVi": "cảm biến", "explanationVi": "Thiết bị nhận biết ánh sáng, khoảng cách, độ ẩm hoặc chuyển động.", "exampleEn": "An ultrasonic sensor helps a robot avoid walls.", "exampleVi": "Cảm biến siêu âm giúp rô-bốt tránh tường." },
                    "automated": { "phonetic": "/ˈɔːtəmeɪtɪd/", "partOfSpeech": "adjective", "meaningVi": "tự động hóa", "explanationVi": "Vận hành bằng máy móc hay phần mềm mà không cần điều khiển thủ công liên tục.", "exampleEn": "We built an automated watering timer.", "exampleVi": "Nhóm em chế tạo bộ hẹn giờ tưới nước tự động." },
                    "trial and error": { "phonetic": "/ˌtraɪəl ænd ˈerər/", "partOfSpeech": "noun phrase", "meaningVi": "thử nghiệm và sửa sai", "explanationVi": "Quá trình làm thử nhiều cách, rút kinh nghiệm từ lỗi để tìm ra giải pháp tối ưu.", "exampleEn": "Engineers solve tough problems through trial and error.", "exampleVi": "Kỹ sư giải quyết bài toán khó qua thử nghiệm và sửa sai." },
                    "clue": { "phonetic": "/kluː/", "partOfSpeech": "noun", "meaningVi": "manh mối, gợi ý", "explanationVi": "Thông tin giúp ta tìm ra lời giải hoặc hiểu nguyên nhân.", "exampleEn": "The error message gives us a helpful clue.", "exampleVi": "Thông báo lỗi mang lại gợi ý rất hữu ích." }
                },
                "questions": [
                    {
                        "question": "What project did one Robotics team program last semester?",
                        "options": ["A racing video game", "An automated plant-watering system", "A pizza delivery drone", "A digital clock"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc nêu: 'programmed an automated plant-watering system for the biology garden'."
                    },
                    {
                        "question": "How do club members view mistakes during testing?",
                        "options": ["As reasons to quit immediately", "As clues leading to smarter designs", "As strict exam failures", "As unnecessary rules"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối kết luận: 'mistakes are actually clues leading to smarter designs'."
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
            id: "c2-write-2".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "Email Inviting a Pen Pal to a Local Festival".into(),
            title_vi: "Viết Email (70–120 từ) mời bạn nước ngoài dự Lễ hội Việt Nam".into(),
            cefr: "A2 / B1".into(),
            topic: "Festivals & Letters".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "promptEn": "Write a friendly email (70–120 words) inviting your international pen pal to a Vietnamese festival (such as Mid-Autumn Festival or Tet). Describe two special activities you can enjoy together.",
                "promptVi": "Viết một bức thư điện tử thân mật (70–120 từ) mời bạn quốc tế tham dự một lễ hội Việt Nam và giới thiệu 2 hoạt động thú vị cùng trải nghiệm.",
                "wordBank": ["Dear", "invite", "celebrate", "traditional", "lantern", "delicious", "looking forward to", "best wishes"],
                "starterTemplate": "Dear Emma,\nHow are you doing? Next month, our town will celebrate the Mid-Autumn Festival, and I would love to invite you to join my family!",
                "minWords": 50,
                "maxWords": 150
            }),
        },
        LessonRecord {
            id: "c2-write-3".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "Three Practical Ways to Make Our School Greener".into(),
            title_vi: "Viết đoạn văn (70–110 từ): Đề xuất giúp trường học xanh hơn".into(),
            cefr: "A2 / B1".into(),
            topic: "Environment".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "promptEn": "Write a structured paragraph (70–110 words) suggesting three practical actions students can take to protect the school environment (for example: sorting waste, saving power, reusing bottles).",
                "promptVi": "Viết một đoạn văn mạch lạc đề xuất 3 hành động thiết thực học sinh có thể làm để trường học xanh – sạch – đẹp hơn.",
                "wordBank": ["firstly", "secondly", "finally", "recycle", "reusable", "turn off", "plastic waste", "cleaner"],
                "starterTemplate": "Protecting our school environment starts with small daily actions. Firstly, every classroom should place two separate bins for paper and plastic waste.",
                "minWords": 50,
                "maxWords": 140
            }),
        },
        LessonRecord {
            id: "c2-write-4".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "Should Secondary Students Limit Daily Smartphone Time?".into(),
            title_vi: "Viết đoạn nêu quan điểm (80–120 từ): Giới hạn giờ dùng điện thoại".into(),
            cefr: "B1".into(),
            topic: "Technology & Teens".into(),
            duration_minutes: 12,
            is_custom: false,
            content: json!({
                "promptEn": "Write an opinion paragraph (80–120 words) answering whether secondary students should limit leisure smartphone time on school nights. Give two clear reasons with examples.",
                "promptVi": "Viết đoạn văn bày tỏ quan điểm: học sinh THCS có nên giới hạn thời gian giải trí trên điện thoại vào tối đi học hay không, kèm 2 lý do cụ thể.",
                "wordBank": ["in my opinion", "concentrate", "sleep quality", "however", "educational apps", "balance", "therefore"],
                "starterTemplate": "In my opinion, secondary students should limit leisure smartphone use on school nights. First, reducing screen time before bed greatly improves sleep quality and morning focus.",
                "minWords": 55,
                "maxWords": 150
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
            id: "c2-roleplay-5".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Organizing a Vietnamese Culture & Food Booth".into(),
            title_vi: "Lên kế hoạch gian hàng Văn hóa & Ẩm thực tại Trường".into(),
            cefr: "A2 / B1".into(),
            topic: "Culture & Teamwork".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Culture Club Advisor (Ms. Mai)",
                "voiceRole": "teacher",
                "openingEn": "Hello! Next Saturday is our school International Culture Day. Which Vietnamese dish, game, or craft does your group want to showcase at our booth?",
                "openingVi": "Chào em! Thứ Bảy tới là Ngày hội Văn hóa Quốc tế của trường. Nhóm em muốn giới thiệu món ăn, trò chơi dân gian hay đồ thủ công nào ở gian hàng của mình?",
                "goals": [
                    "Đề xuất món ăn hoặc hoạt động văn hóa chủ đạo cho gian hàng",
                    "Bàn cách trang trí và phân công chuẩn bị nguyên liệu",
                    "Cam kết giữ vệ sinh xanh và cảm ơn cô cố vấn"
                ],
                "starterHints": [
                    { "en": "We want to showcase Banh Mi and teach guests how to paint paper fans!", "vi": "Nhóm em muốn giới thiệu Bánh Mì và hướng dẫn khách vẽ quạt giấy ạ!" },
                    { "en": "We can decorate the booth with silk lanterns from Hoi An.", "vi": "Chúng em có thể trang trí gian hàng bằng đèn lồng lụa Hội An." }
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
        LessonRecord {
            id: "c2-listen-5".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Natural Wonders: Ha Long Bay & Phong Nha Cave".into(),
            title_vi: "Kỳ quan Thiên nhiên: Vịnh Hạ Long & Động Phong Nha".into(),
            cefr: "A2 / B1".into(),
            topic: "Natural Wonders".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "script": "Vietnam is famous for breathtaking limestone landscapes recognized by UNESCO. In the north, Ha Long Bay features more than one thousand six hundred emerald islands rising from calm green waters. Further south, Phong Nha–Ke Bang National Park hides underground rivers and colossal caves formed millions of years ago. Tourists must protect these fragile ecosystems by never leaving trash behind.",
                "translationVi": "Việt Nam nổi tiếng với những cảnh quan núi đá vôi ngoạn mục được UNESCO công nhận. Ở phía Bắc, Vịnh Hạ Long sở hữu hơn 1.600 hòn đảo ngọc bích vươn lên từ làn nước xanh êm ả. Xuôi về phía Nam, Vườn quốc gia Phong Nha–Kẻ Bàng ẩn chứa các dòng sông ngầm và hang động khổng lồ hình thành hàng triệu năm trước. Du khách cần bảo vệ hệ sinh thái mong manh này bằng cách tuyệt đối không xả rác.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "About how many islands does Ha Long Bay feature?",
                        "options": ["Around 200 islands", "Over 1,600 islands", "Exactly 50 islands", "Five hundred caves"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nêu rõ: 'more than one thousand six hundred emerald islands' (hơn 1.600 đảo)."
                    },
                    {
                        "type": "mcq",
                        "question": "How should visitors protect these fragile natural wonders?",
                        "options": ["By building tall hotels on islands", "By never leaving trash behind", "By feeding wild birds snacks", "By painting cave walls"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối nhắn nhủ: 'by never leaving trash behind'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Phong Nha–Ke Bang National Park hides underground rivers and ______ caves.",
                    "answer": "colossal",
                    "hintVi": "Khổng lồ, to lớn (tính từ)"
                },
                "dictation": "Vietnam is famous for breathtaking limestone landscapes recognized by UNESCO."
            }),
        },
        LessonRecord {
            id: "c2-listen-6".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Exploring Outer Space & Teen Astronomy Club".into(),
            title_vi: "Khám phá Vũ trụ & CLB Thiên văn học đường".into(),
            cefr: "B1".into(),
            topic: "Science & Space".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "script": "Tonight our school Astronomy Club sets up two telescopes on the rooftop to watch Jupiter and Saturn! Remember that light takes over eight minutes to travel from the Sun to Earth. If you dream of becoming an aerospace engineer or astronaut someday, mastering Physics, Mathematics, and clear English communication will help you collaborate with international space teams.",
                "translationVi": "Tối nay CLB Thiên văn trường mình lắp đặt hai kính thiên văn trên sân thượng để ngắm Sao Mộc và Sao Thổ! Hãy nhớ rằng ánh sáng mất hơn 8 phút để truyền từ Mặt Trời tới Trái Đất. Nếu bạn mơ ước trở thành kỹ sư hàng không vũ trụ hoặc phi hành gia, việc làm chủ Vật lý, Toán học và giao tiếp tiếng Anh rõ ràng sẽ giúp bạn hợp tác cùng các đội ngũ không gian quốc tế.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "Which two planets does the Astronomy Club watch tonight?",
                        "options": ["Mars and Venus", "Jupiter and Saturn", "Mercury and Neptune", "Moon and Pluto"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nói: 'watch Jupiter and Saturn!' (Sao Mộc và Sao Thổ)."
                    },
                    {
                        "type": "mcq",
                        "question": "How long does sunlight take to reach Earth?",
                        "options": ["About 8 seconds", "Over 8 minutes", "Two hours", "One whole day"],
                        "correctIndex": 1,
                        "explanationVi": "Thông tin khoa học nêu: 'takes over eight minutes to travel from the Sun to Earth'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Tonight our Astronomy Club sets up two ______ on the rooftop.",
                    "answer": "telescopes",
                    "hintVi": "Kính thiên văn (số nhiều)"
                },
                "dictation": "Clear English communication helps you collaborate with international space teams."
            }),
        },
        LessonRecord {
            id: "c2-listen-7".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Essential Life Skills: First Aid & Safe Volunteering".into(),
            title_vi: "Kỹ năng sống: Sơ cứu cơ bản & Tình nguyện an toàn".into(),
            cefr: "A2 / B1".into(),
            topic: "Life Skills".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "script": "Welcome to Saturday's Life Skills workshop! Before joining any river cleanup or mountain charity trip, volunteers need three basic habits: always pack drinking water, wear sturdy closed-toe shoes, and know where the school nurse's first-aid kit is kept. Staying calm during minor scrapes or sudden rain makes teamwork safer for everybody.",
                "translationVi": "Chào mừng đến buổi tập huấn Kỹ năng sống thứ Bảy! Trước khi tham gia dọn sạch bờ sông hay chuyến thiện nguyện miền núi, tình nguyện viên cần 3 thói quen cơ bản: luôn mang nước uống, đi giày kín mũi chắc chắn và biết vị trí túi sơ cứu của y tá trường. Giữ bình tĩnh khi trầy xước nhẹ hay gặp mưa bất chợt giúp làm việc nhóm an toàn cho mọi người.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "Which footwear is recommended before joining outdoor cleanup trips?",
                        "options": ["Soft flip-flops", "Sturdy closed-toe shoes", "Plastic socks", "High heels"],
                        "correctIndex": 1,
                        "explanationVi": "Hướng dẫn khuyên: 'wear sturdy closed-toe shoes' (giày kín mũi chắc chắn)."
                    },
                    {
                        "type": "mcq",
                        "question": "Why should volunteers stay calm during minor scrapes or rain?",
                        "options": ["To finish snacks faster", "To make teamwork safer for everybody", "To cancel future trips", "To hide first-aid kits"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối giải thích: 'makes teamwork safer for everybody'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Know where the school nurse's ______ kit is kept.",
                    "answer": "first-aid",
                    "hintVi": "Túi sơ cứu (có dấu gạch nối)"
                },
                "dictation": "Always pack drinking water and wear sturdy closed-toe shoes."
            }),
        },
        LessonRecord {
            id: "c2-speak-5".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Diphthongs /ɪə/ vs /eə/ & First Conditional".into(),
            title_vi: "Phân biệt /ɪə/ - /eə/ & Câu điều kiện loại 1".into(),
            cefr: "A2 / B1".into(),
            topic: "Pronunciation & Grammar".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Sit near the clear lake over there and breathe fresh air.",
                        "ipa": "/sɪt nɪər ðə klɪər leɪk ˈoʊvər ðeər ænd briːð freʃ eər/",
                        "meaningVi": "Ngồi gần mặt hồ trong vắt đằng kia và hít thở không khí trong lành nhé.",
                        "focusTipVi": "'near, clear' dùng nguyên âm đôi /ɪə/ (ngậm nhẹ); 'there, air' mở miệng sang /eə/."
                    },
                    {
                        "text": "If we conserve rare wildlife, natural wonders will stay healthy.",
                        "ipa": "/ɪf wiː kənˈsɜːrv reər ˈwaɪldlaɪf, ˈnætʃrəl ˈwʌndərz wɪl steɪ ˈhelθi/",
                        "meaningVi": "Nếu chúng ta bảo tồn động vật quý hiếm, kỳ quan thiên nhiên sẽ luôn khỏe mạnh.",
                        "focusTipVi": "Ngắt hơi nhẹ ở dấu phẩy sau mệnh đề 'If...' và bật /r/ rõ ở 'rare'."
                    },
                    {
                        "text": "Can you hear those cheerful cheers from the volunteer team?",
                        "ipa": "/kæn juː hɪər ðoʊz ˈtʃɪərfəl tʃɪərz frʌm ðə ˌvɒlənˈtɪər tiːm/",
                        "meaningVi": "Bạn có nghe thấy tiếng reo vui vẻ từ đội tình nguyện viên không?",
                        "focusTipVi": "'hear', 'cheerful', 'cheers', 'volunteer' đều chứa nguyên âm đôi /ɪə/!"
                    },
                    {
                        "text": "Take care when wearing safety gear on the fairground tour.",
                        "ipa": "/teɪk keər wen ˈweərɪŋ ˈseɪfti ɡɪər ɒn ðə ˈfeərɡraʊnd tʊər/",
                        "meaningVi": "Hãy cẩn thận khi mang đồ bảo hộ trong chuyến tham quan hội chợ.",
                        "focusTipVi": "'care, wearing, fairground' dùng /eə/, còn 'gear' dùng /ɪə/."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-speak-6".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Second Conditional & Future Career Dreams".into(),
            title_vi: "Câu điều kiện loại 2 & Ước mơ nghề nghiệp".into(),
            cefr: "B1".into(),
            topic: "Careers & Dreams".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "If I became a tour guide, I would introduce Ha Long Bay to the world.",
                        "ipa": "/ɪf aɪ bɪˈkeɪm ə tʊər ɡaɪd, aɪ wʊd ˌɪntrəˈdjuːs hɑː lɒŋ beɪ tə ðə wɜːrld/",
                        "meaningVi": "Nếu trở thành hướng dẫn viên du lịch, mình sẽ giới thiệu Vịnh Hạ Long với thế giới.",
                        "focusTipVi": "Không bỏ sót âm /d/ nhẹ ở 'would' khi đọc nối câu điều kiện."
                    },
                    {
                        "text": "If I had more free time, I would learn astronomy and robotics.",
                        "ipa": "/ɪf aɪ hæd mɔːr friː taɪm, aɪ wʊd lɜːrn əˈstrɒnəmi ænd roʊˈbɒtɪks/",
                        "meaningVi": "Nếu có nhiều thời gian rảnh hơn, mình sẽ học thiên văn học và chế tạo rô-bốt.",
                        "focusTipVi": "Đọc 'astronomy' nhấn âm 2 (/əˈstrɒ-/) và 'robotics' nhấn âm 2 (/ˈbɒ-/)."
                    },
                    {
                        "text": "Being patient and curious helps young students thrive in teamwork.",
                        "ipa": "/ˈbiːɪŋ ˈpeɪʃənt ænd ˈkjʊəriəs helps jʌŋ ˈstjuːdənts θraɪv ɪn ˈtiːmwɜːrk/",
                        "meaningVi": "Kiên nhẫn và ham học hỏi giúp học sinh phát triển mạnh trong làm việc nhóm.",
                        "focusTipVi": "Chú ý /ʃ/ trong 'patient' và /θr/ trong 'thrive'."
                    },
                    {
                        "text": "Which soft skills matter most for an engineer or journalist today?",
                        "ipa": "/wɪtʃ sɒft skɪlz ˈmætər moʊst fɔːr æn ˌendʒɪˈnɪər ɔːr ˈdʒɜːrnəlɪst təˈdeɪ/",
                        "meaningVi": "Những kỹ năng mềm nào quan trọng nhất cho kỹ sư hay nhà báo ngày nay?",
                        "focusTipVi": "Nhấn trọng âm chính ở âm cuối 'en-gi-NEER' (/ˌendʒɪˈnɪər/) và âm đầu 'JOUR-na-list'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-5".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Standing Up Kindly Against School Bullying".into(),
            title_vi: "Xây dựng Trường học Thân thiện & Chống Bắt nạt".into(),
            cefr: "B1".into(),
            topic: "School Kindness & Anti-Bullying".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "A supportive school feels safe for every learner, both in hallways and in online group chats. Bullying—whether teasing someone's accent or excluding classmates from digital groups—creates quiet stress that harms confidence. Psychologists encourage bystanders to become allies: sit beside a lonely peer at lunch, report mean screenshots to a trusted teacher, and choose encouraging words instead of mocking laughter.",
                "translationVi": "Một ngôi trường gắn kết mang lại cảm giác an toàn cho mọi học sinh, cả ngoài hành lang lẫn trong nhóm chat trực tuyến. Hành vi bắt nạt—dù là trêu chọc giọng nói hay cố tình loại bạn ra khỏi nhóm mạng—đều tạo áp lực âm thầm làm tổn thương sự tự tin. Chuyên gia tâm lý khuyến khích người chứng kiến hãy trở thành người đồng hành: ngồi cạnh bạn đang lẻ loi giờ ăn trưa, báo cáo ảnh chụp tin nhắn xấu cho thầy cô tin cậy và chọn lời động viên thay cho tiếng cười cợt.",
                "glossary": {
                    "bystander": { "phonetic": "/ˈbaɪstændər/", "partOfSpeech": "noun", "meaningVi": "người chứng kiến (ngoài cuộc)", "explanationVi": "Người nhìn thấy sự việc xảy ra xung quanh nhưng chưa tham gia.", "exampleEn": "A helpful bystander speaks up with kindness.", "exampleVi": "Người chứng kiến tích cực biết lên tiếng bằng sự tử tế." },
                    "ally": { "phonetic": "/ˈælaɪ/", "partOfSpeech": "noun", "meaningVi": "người bạn đồng hành, đồng minh", "explanationVi": "Người đứng về phía bạn để bảo vệ, lắng nghe và hỗ trợ.", "exampleEn": "Be an ally to new classmates.", "exampleVi": "Hãy là người đồng hành với bạn mới vào lớp." },
                    "exclude": { "phonetic": "/ɪkˈskluːd/", "partOfSpeech": "verb", "meaningVi": "cô lập, loại trừ", "explanationVi": "Không cho ai đó tham gia hoạt động hoặc nhóm chung.", "exampleEn": "Never exclude friends from team games.", "exampleVi": "Đừng bao giờ cô lập bạn khỏi trò chơi tập thể." },
                    "confidence": { "phonetic": "/ˈkɒnfɪdəns/", "partOfSpeech": "noun", "meaningVi": "sự tự tin", "explanationVi": "Niềm tin vào giá trị và khả năng của bản thân.", "exampleEn": "Kind feedback builds students' confidence.", "exampleVi": "Lời góp ý tử tế giúp xây dựng sự tự tin cho học sinh." },
                    "trusted": { "phonetic": "/ˈtrʌstɪd/", "partOfSpeech": "adjective", "meaningVi": "đáng tin cậy", "explanationVi": "Người lớn hoặc bạn bè luôn lắng nghe và giúp đỡ an toàn.", "exampleEn": "Talk to a trusted teacher or parent.", "exampleVi": "Hãy chia sẻ với thầy cô hoặc cha mẹ đáng tin cậy." }
                },
                "questions": [
                    {
                        "question": "According to the passage, where can school bullying happen?",
                        "options": ["Only in sports stadiums", "Both in school hallways and online group chats", "Only during summer vacations", "Nowhere near classrooms"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu nêu rõ: 'both in hallways and in online group chats'."
                    },
                    {
                        "question": "How can a bystander become an ally?",
                        "options": ["Laugh quietly at jokes", "Sit beside a lonely peer and tell a trusted teacher", "Ignore every classmate", "Forward mean screenshots to strangers"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc hướng dẫn: 'sit beside a lonely peer at lunch, report mean screenshots to a trusted teacher'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-6".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Early Career Exploration & Practical Soft Skills".into(),
            title_vi: "Hướng nghiệp Sớm & Kỹ năng Mềm Tuổi THCS".into(),
            cefr: "A2 / B1".into(),
            topic: "Career & Soft Skills".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "Secondary school is not too early to explore what kind of work sparks your curiosity! Rather than choosing just one job title at age thirteen, career counselors suggest noticing which daily tasks give you energy—such as sketching posters, fixing gadgets, organizing class events, or helping friends solve math puzzles. Pairing academic subjects with soft skills like active listening and time management prepares teens smoothly for high school and beyond.",
                "translationVi": "Bậc THCS không hề quá sớm để khám phá xem công việc nào khơi gợi trí tò mò của bạn! Thay vì phải chọn cứng một chức danh nghề nghiệp ở tuổi 13, cố vấn hướng nghiệp gợi ý hãy để ý xem nhiệm vụ hằng ngày nào mang lại cho bạn hứng thú—như phác thảo áp phích, sửa đồ điện nhỏ, tổ chức sự kiện lớp hay giúp bạn giải toán. Kết hợp môn học văn hóa cùng kỹ năng mềm như lắng nghe tích cực và quản lý thời gian sẽ chuẩn bị vững vàng cho bậc THPT và xa hơn nữa.",
                "glossary": {
                    "curiosity": { "phonetic": "/ˌkjʊəriˈɒsəti/", "partOfSpeech": "noun", "meaningVi": "trí tò mò, ham học hỏi", "explanationVi": "Mong muốn tìm hiểu sâu hơn về thế giới xung quanh.", "exampleEn": "Curiosity drives great scientific discoveries.", "exampleVi": "Trí tò mò thúc đẩy nhiều phát minh khoa học vĩ đại." },
                    "counselor": { "phonetic": "/ˈkaʊnsələr/", "partOfSpeech": "noun", "meaningVi": "cố vấn, chuyên gia tư vấn", "explanationVi": "Người lắng nghe và định hướng học tập, tâm lý hoặc nghề nghiệp.", "exampleEn": "Our school counselor gave helpful advice.", "exampleVi": "Cô cố vấn trường đưa ra lời khuyên rất hữu ích." },
                    "sketch": { "phonetic": "/sketʃ/", "partOfSpeech": "verb", "meaningVi": "phác thảo, vẽ nhanh", "explanationVi": "Vẽ phác nét ý tưởng sơ bộ bằng bút chì hoặc bảng vẽ.", "exampleEn": "Minh loves to sketch robot designs.", "exampleVi": "Minh thích phác thảo bản vẽ rô-bốt." },
                    "active listening": { "phonetic": "/ˈæktɪv ˈlɪsnɪŋ/", "partOfSpeech": "noun phrase", "meaningVi": "lắng nghe tích cực", "explanationVi": "Tập trung chú ý, thấu hiểu ý người nói trước khi phản hồi.", "exampleEn": "Active listening makes teamwork peaceful.", "exampleVi": "Lắng nghe tích cực giúp làm việc nhóm hòa thuận." },
                    "time management": { "phonetic": "/taɪm ˈmænɪdʒmənt/", "partOfSpeech": "noun phrase", "meaningVi": "quản lý thời gian", "explanationVi": "Sắp xếp lịch học và nghỉ ngơi khoa học để hoàn thành việc đúng hạn.", "exampleEn": "Good time management lowers exam stress.", "exampleVi": "Quản lý thời gian tốt giúp giảm căng thẳng thi cử." }
                },
                "questions": [
                    {
                        "question": "What do career counselors recommend instead of picking just one job title at age 13?",
                        "options": ["Stopping all hobbies", "Noticing which daily tasks give you energy and curiosity", "Skipping math classes", "Memorizing salary lists"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc nêu: 'noticing which daily tasks give you energy'."
                    },
                    {
                        "question": "Which two soft skills are highlighted in the last sentence?",
                        "options": ["Fast typing and gaming", "Active listening and time management", "Public singing and cooking", "Swimming and cycling"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối liệt kê: 'soft skills like active listening and time management'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-7".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Red Planet Rovers: How Scientists Explore Mars".into(),
            title_vi: "Xe tự hành Hành tinh Đỏ: Khám phá Sao Hỏa".into(),
            cefr: "B1".into(),
            topic: "Science & Space".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "Because Mars sits millions of kilometers away from Earth, robotic rovers serve as scientists' eyes and hands on the rocky Red Planet. Equipped with solar batteries, panoramic cameras, and miniature chemical labs, rovers analyze ancient dry riverbeds to search for clues of past water. Sending a single radio instruction takes several minutes, so engineers program autonomous navigation to help rovers steer safely past sharp boulders.",
                "translationVi": "Vì Sao Hỏa cách Trái Đất hàng triệu km, các xe tự hành đóng vai trò như đôi mắt và bàn tay của nhà khoa học trên Hành tinh Đỏ đầy đá. Được trang bị pin mặt trời, camera toàn cảnh và phòng thí nghiệm hóa học thu nhỏ, xe tự hành phân tích lòng sông khô cổ đại để tìm dấu vết nước xưa. Việc gửi một lệnh vô tuyến mất vài phút, nên kỹ sư lập trình khả năng tự dẫn đường giúp xe né an toàn qua những tảng đá sắc nhọn.",
                "glossary": {
                    "rover": { "phonetic": "/ˈroʊvər/", "partOfSpeech": "noun", "meaningVi": "xe tự hành thám hiểm", "explanationVi": "Rô-bốt có bánh xe di chuyển khám phá bề mặt Mặt Trăng hoặc Sao Hỏa.", "exampleEn": "A Mars rover sends photos back to Earth.", "exampleVi": "Xe tự hành Sao Hỏa gửi ảnh về Trái Đất." },
                    "miniature": { "phonetic": "/ˈmɪnətʃər/", "partOfSpeech": "adjective", "meaningVi": "thu nhỏ, tí hon", "explanationVi": "Phiên bản kích thước rất nhỏ nhưng vẫn hoạt động đầy đủ.", "exampleEn": "The rover carries a miniature soil lab.", "exampleVi": "Xe tự hành mang theo phòng lab đất thu nhỏ." },
                    "ancient": { "phonetic": "/ˈeɪnʃənt/", "partOfSpeech": "adjective", "meaningVi": "cổ đại, xa xưa", "explanationVi": "Tồn tại từ rất lâu trong quá khứ hàng triệu hoặc nghìn năm trước.", "exampleEn": "Scientists study ancient riverbeds on Mars.", "exampleVi": "Nhà khoa học nghiên cứu lòng sông cổ trên Sao Hỏa." },
                    "autonomous": { "phonetic": "/ɔːˈtɒnəməs/", "partOfSpeech": "adjective", "meaningVi": "tự hành, tự chủ", "explanationVi": "Có thể tự xử lý và di chuyển không cần điều khiển từng giây.", "exampleEn": "Autonomous software avoids big rocks.", "exampleVi": "Phần mềm tự hành giúp né tảng đá lớn." },
                    "boulder": { "phonetic": "/ˈboʊldər/", "partOfSpeech": "noun", "meaningVi": "tảng đá lớn", "explanationVi": "Khối đá to trên sườn núi hoặc bề mặt hành tinh.", "exampleEn": "The rover drove safely around a boulder.", "exampleVi": "Xe tự hành đi vòng an toàn qua tảng đá lớn." }
                },
                "questions": [
                    {
                        "question": "Why do scientists search ancient dry riverbeds on Mars?",
                        "options": ["To build swimming pools", "To find clues of past water", "To collect wooden boats", "To mine gold coins"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc viết: 'analyze ancient dry riverbeds to search for clues of past water'."
                    },
                    {
                        "question": "Why must Mars rovers use autonomous navigation?",
                        "options": ["Because radio instructions take several minutes to arrive", "Because solar batteries weigh too much", "Because Mars has noisy traffic", "Because engineers forget passwords"],
                        "correctIndex": 0,
                        "explanationVi": "Câu cuối giải thích: 'Sending a single radio instruction takes several minutes, so engineers program autonomous navigation'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-write-5".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "Describing a Natural Wonder of Vietnam".into(),
            title_vi: "Viết đoạn văn (80–120 từ) Giới thiệu Kỳ quan Thiên nhiên Việt Nam".into(),
            cefr: "A2 / B1".into(),
            topic: "Natural Wonders".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "promptEn": "Write a descriptive paragraph (80–120 words) introducing a natural wonder of Vietnam (such as Ha Long Bay, Phong Nha Cave, or Phu Quoc Island). Mention where it is located, its stunning scenery, and one tip for eco-friendly tourism.",
                "promptVi": "Viết đoạn văn (80–120 từ) giới thiệu một kỳ quan thiên nhiên Việt Nam: vị trí ở đâu, cảnh đẹp nổi bật và một lời khuyên du lịch xanh bảo vệ môi trường.",
                "wordBank": ["located in", "breathtaking", "limestone", "emerald", "attract", "preserve", "reusable", "unforgettable"],
                "starterTemplate": "Ha Long Bay, located in Quang Ninh Province in northern Vietnam, is one of the world's most breathtaking natural wonders. Thousands of emerald limestone islands rise peacefully above clear waters...",
                "minWords": 55,
                "maxWords": 150
            }),
        },
        LessonRecord {
            id: "c2-write-6".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "My Dream Future Career & Skills to Develop".into(),
            title_vi: "Viết đoạn văn (80–120 từ): Nghề nghiệp mơ ước & Kỹ năng cần rèn".into(),
            cefr: "B1".into(),
            topic: "Careers & Dreams".into(),
            duration_minutes: 11,
            is_custom: false,
            content: json!({
                "promptEn": "Write a paragraph (80–120 words) about a career you admire (e.g., software developer, doctor, English teacher, or environmental engineer). Explain why this job helps society and two skills you are practicing now.",
                "promptVi": "Viết đoạn văn (80–120 từ) chia sẻ về nghề nghiệp mơ ước của em, ý nghĩa đóng góp cho xã hội và hai kỹ năng em đang rèn luyện ngay từ bây giờ.",
                "wordBank": ["dream career", "inspire", "contribute", "soft skills", "problem-solving", "communication", "determined", "achieve"],
                "starterTemplate": "In the future, I dream of becoming an environmental engineer because I want to design clean water solutions for rural communities. To achieve this goal, I am practicing teamwork and English communication...",
                "minWords": 55,
                "maxWords": 150
            }),
        },
        LessonRecord {
            id: "c2-roleplay-6".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Interviewing for the School English Press Club".into(),
            title_vi: "Phỏng vấn Gia nhập Câu lạc bộ Báo chí Học đường".into(),
            cefr: "B1".into(),
            topic: "Clubs & Journalism".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Press Club Editor (Minh Anh)",
                "voiceRole": "teacher",
                "openingEn": "Hi! Welcome to our School English Press Club interview! Which role excites you more—writing student stories, photography, or interviewing teachers—and why?",
                "openingVi": "Chào bạn! Chào mừng đến buổi phỏng vấn CLB Báo chí Tiếng Anh của trường! Bạn hào hứng với vai trò nào hơn—viết bài học đường, nhiếp ảnh hay phỏng vấn thầy cô—và vì sao?",
                "goals": [
                    "Chọn vai trò yêu thích và nêu điểm mạnh bản thân",
                    "Đề xuất một chủ đề bài báo học đường hấp dẫn",
                    "Cam kết đúng hạn nộp bài và cảm ơn"
                ],
                "starterHints": [
                    { "en": "I love writing student stories and interviewing teachers about fun school clubs.", "vi": "Mình thích viết truyện học đường và phỏng vấn thầy cô về các CLB." },
                    { "en": "Could we write an article on how students stop online bullying kindly?", "vi": "Chúng ta có thể viết bài về cách học sinh ngăn bắt nạt trực tuyến không?" }
                ]
            }),
        },
        LessonRecord {
            id: "c2-roleplay-7".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Seeing the School Nurse & Health Check-up".into(),
            title_vi: "Khám sức khỏe & Xin lời khuyên ở Phòng Y tế Trường".into(),
            cefr: "A2 / B1".into(),
            topic: "Health & School".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Friendly School Nurse",
                "voiceRole": "teacher",
                "openingEn": "Hello! Come on into the school health room. Are you here for your annual check-up, or have you been feeling tired lately?",
                "openingVi": "Chào em! Mời em vào phòng y tế trường nhé. Em đến khám sức khỏe định kỳ hay gần đây thấy hơi mệt mỏi?",
                "goals": [
                    "Mô tả triệu chứng hoặc lý do khám sức khỏe",
                    "Chia sẻ thói quen ngủ nghỉ/uống nước/dùng màn hình",
                    "Ghi nhớ lời khuyên bác sĩ học đường và cảm ơn"
                ],
                "starterHints": [
                    { "en": "Lately my eyes feel a bit tired from looking at screens before bed.", "vi": "Gần đây mắt em hơi mỏi do nhìn màn hình trước khi ngủ." },
                    { "en": "I am here for my annual check-up and eyesight test.", "vi": "Em đến khám định kỳ và đo thị lực ạ." }
                ]
            }),
        },
        LessonRecord {
            id: "c2-listen-8".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Smart Study Habits & Teen Digital Balance".into(),
            title_vi: "Thói quen Học thông minh & An toàn Mạng cho tuổi Teen".into(),
            cefr: "A2 / B1".into(),
            topic: "Digital Wellness & Study".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "script": "Teenagers today spend an average of four hours a day online, yet smart digital balance makes both grades and moods much better. Audio coaches recommend using the 25-minute Pomodoro timer for homework while keeping phones face down in another room. Also, remember never to share home addresses, school ID photos, or private passwords even in friendly gaming chats!",
                "translationVi": "Thanh thiếu niên ngày nay dành trung bình bốn tiếng mỗi ngày trực tuyến, nhưng cân bằng số thông minh giúp cả điểm số lẫn tâm trạng tốt hơn hẳn. Các cố vấn học tập khuyên dùng đồng hồ Pomodoro 25 phút khi làm bài và đặt điện thoại úp xuống ở phòng khác. Ngoài ra, đừng bao giờ chia sẻ địa chỉ nhà, ảnh thẻ học sinh hay mật khẩu riêng tư ngay cả trong khung chat game thân quen!",
                "recommendedSpeed": 0.95,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "How long is one recommended Pomodoro study block?",
                        "options": ["10 minutes", "25 minutes", "60 minutes", "90 minutes"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nhắc đến 'using the 25-minute Pomodoro timer for homework'."
                    },
                    {
                        "type": "mcq",
                        "question": "Which information should teens NEVER share in online chats?",
                        "options": ["Favorite music", "Sports scores", "Home addresses and private passwords", "Homework book titles"],
                        "correctIndex": 2,
                        "explanationVi": "Câu cuối dặn rõ không bao giờ chia sẻ 'home addresses, school ID photos, or private passwords'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Smart digital ______ makes both grades and moods much better.",
                    "answer": "balance",
                    "hintVi": "Sự cân bằng"
                },
                "dictation": "Smart digital balance makes both grades and moods much better."
            }),
        },
        LessonRecord {
            id: "c2-speak-7".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Pronunciation: Word Stress in 3-Syllable Words & Inventions".into(),
            title_vi: "Phát âm: Trọng âm từ 3 âm tiết & Phát minh Khoa học".into(),
            cefr: "A2 / B1".into(),
            topic: "Inventions & Pronunciation".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "The invention of the compass transformed global ocean discovery.",
                        "ipa": "/ði ɪnˈvenʃən əv ðə ˈkʌmpəs trænsˈfɔːrmd ˈɡloʊbəl ˈoʊʃən dɪˈskʌvəri/",
                        "meaningVi": "Phát minh ra la bàn đã thay đổi hoàn toàn hành trình khám phá đại dương toàn cầu.",
                        "focusTipVi": "Các danh từ tận cùng bằng '-tion' có trọng âm rơi ngay trước nó: in-VEN-tion, ex-plo-RA-tion."
                    },
                    {
                        "text": "Clever engineers designed lightweight solar bicycles for city commuters.",
                        "ipa": "/ˈklevər ˌendʒɪˈnɪərz dɪˈzaɪnd ˈlaɪtweɪt ˈsoʊlər ˈbaɪsɪkəlz fɔːr ˈsɪti kəˈmjuːtərz/",
                        "meaningVi": "Các kỹ sư tài năng thiết kế xe đạp năng lượng mặt trời siêu nhẹ cho người đi làm.",
                        "focusTipVi": "Nhấn âm 3 với 'en-gi-NEERS', âm 2 với 'com-MU-ters' và âm 1 với 'BI-cycles'."
                    },
                    {
                        "text": "Electric light bulbs helped students read safely every evening.",
                        "ipa": "/ɪˈlektrɪk laɪt bʌlbz helpt ˈstjuːdənts riːd ˈseɪfli ˈevri ˈiːvnɪŋ/",
                        "meaningVi": "Bóng đèn điện giúp học sinh đọc sách an toàn mỗi buổi tối.",
                        "focusTipVi": "Đọc nối âm nhẹ giữa 'helped' (/t/) và 'students', tránh thêm nguyên âm thừa."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-speak-8".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Fluency: Sports Teamwork & Vietnamese Street Food".into(),
            title_vi: "Nói trôi chảy: Tinh thần Thể thao & Ẩm thực Việt".into(),
            cefr: "A2 / B1".into(),
            topic: "Sports & Culture".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Winning a match feels awesome, yet encouraging teammates matters even more.",
                        "ipa": "/ˈwɪnɪŋ ə mætʃ fiːlz ˈɔːsəm jet ɪnˈkʌrɪdʒɪŋ ˈtiːmmeɪts ˈmætərz ˈiːvən mɔːr/",
                        "meaningVi": "Chiến thắng trận đấu thật tuyệt, nhưng động viên đồng đội còn quan trọng hơn.",
                        "focusTipVi": "Ngắt nhịp tự nhiên ở dấu phẩy sau 'awesome' và nhấn giọng ở 'matters even more'."
                    },
                    {
                        "text": "Crispy banh mi and aromatic pho attract curious visitors from everywhere.",
                        "ipa": "/ˈkrɪspi bɑːn miː ænd ˌærəˈmætɪk fɜː əˈtrækt ˈkjʊəriəs ˈvɪzɪtərz frɒm ˈevriweər/",
                        "meaningVi": "Bánh mì giòn rụm và phở thơm lừng thu hút du khách tò mò từ khắp mọi nơi.",
                        "focusTipVi": "Chú ý trọng âm 'a-ro-MA-tic' và bật rõ âm cuối /t/ ở 'attract'."
                    },
                    {
                        "text": "Our school badminton tournament taught me patience, respect, and resilience.",
                        "ipa": "/aʊər skuːl ˈbædmɪntən ˈtʊərnəmənt tɔːt miː ˈpeɪʃəns rɪˈspekt ænd rɪˈzɪliəns/",
                        "meaningVi": "Giải cầu lông của trường đã dạy mình sự kiên nhẫn, tôn trọng và bền bỉ.",
                        "focusTipVi": "Lên giọng nhẹ ở hai danh từ đầu ('patience↗, respect↗') và hạ giọng cuối câu ('resilience↘')."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-8".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Street Food Stories: Pho, Banh Mi & Community".into(),
            title_vi: "Câu chuyện Ẩm thực Đường phố: Phở, Bánh mì & Cộng đồng".into(),
            cefr: "A2 / B1".into(),
            topic: "Food & Heritage".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "Every dawn along Hanoi and Ho Chi Minh City alleys, street food stalls bring neighbors together long before school bells ring. Simmering beef broth flavored with star anise and cinnamon turns simple rice noodles into comforting bowls of pho. Meanwhile, crispy baguettes filled with pickled carrots, herbs, and grilled pork show how Vietnamese cooks creatively blend global baking with local freshness. Rather than fast food eaten alone, street cuisine celebrates warmth, affordability, and shared morning energy.",
                "translationVi": "Mỗi rạng sáng dọc các con ngõ ở Hà Nội và TP.HCM, những quán ăn vỉa hè gắn kết hàng xóm từ rất lâu trước tiếng trống trường. Nước dùng bò ninh kỹ thơm mùi hoa hồi và quế biến sợi phở giản dị thành tô phở ấm lòng. Trong khi đó, ổ bánh mì giòn rụm kẹp đồ chua, rau thơm và thịt nướng cho thấy sự sáng tạo của người Việt khi hòa quyện kỹ thuật làm bánh quốc tế với nguyên liệu tươi địa phương. Không giống đồ ăn nhanh ăn vội một mình, ẩm thực đường phố tôn vinh sự ấm áp, bình dân và năng lượng chung mỗi sáng.",
                "glossary": {
                    "simmer": { "phonetic": "/ˈsɪmər/", "partOfSpeech": "verb", "meaningVi": "ninh nhỏ lửa", "explanationVi": "Nấu sôi lăn tăn ở nhiệt độ vừa phải để nước dùng ngọt thanh.", "exampleEn": "Good pho broth simmers gently for hours.", "exampleVi": "Nước dùng phở ngon được ninh nhỏ lửa suốt nhiều giờ." },
                    "aromatic": { "phonetic": "/ˌærəˈmætɪk/", "partOfSpeech": "adjective", "meaningVi": "thơm ngào ngạt mùi thảo mộc/gia vị", "explanationVi": "Có mùi hương đặc trưng dễ chịu từ gia vị thiên nhiên.", "exampleEn": "Cinnamon gives the soup an aromatic scent.", "exampleVi": "Quế mang lại hương thơm ngào ngạt cho món súp." },
                    "pickled": { "phonetic": "/ˈpɪkəld/", "partOfSpeech": "adjective", "meaningVi": "muối chua giòn", "explanationVi": "Rau củ ngâm giấm đường giúp cân bằng vị giác.", "exampleEn": "Pickled carrots add crunch to banh mi.", "exampleVi": "Cà rốt muối chua tăng độ giòn cho bánh mì." },
                    "affordability": { "phonetic": "/əˌfɔːrdəˈbɪləti/", "partOfSpeech": "noun", "meaningVi": "giá cả phải chăng", "explanationVi": "Mức giá hợp lý để mọi học sinh và người lao động đều thưởng thức được.", "exampleEn": "Street stalls stand out for freshness and affordability.", "exampleVi": "Quán vỉa hè nổi bật nhờ độ tươi ngon và giá phải chăng." },
                    "cuisine": { "phonetic": "/kwɪˈziːn/", "partOfSpeech": "noun", "meaningVi": "nền ẩm thực", "explanationVi": "Phong cách nấu ăn và văn hóa món ngon của một quốc gia.", "exampleEn": "Vietnamese cuisine delights travelers worldwide.", "exampleVi": "Ẩm thực Việt Nam chinh phục du khách khắp thế giới." }
                },
                "questions": [
                    {
                        "question": "Which spices flavor traditional pho broth in the passage?",
                        "options": ["Chili powder and mint", "Star anise and cinnamon", "Lemon juice and cheese", "Garlic butter and basil"],
                        "correctIndex": 1,
                        "explanationVi": "Bài viết nêu rõ: 'Simmering beef broth flavored with star anise and cinnamon'."
                    },
                    {
                        "question": "Why does the author say banh mi reflects Vietnamese creativity?",
                        "options": ["It replaces rice completely", "It blends global baking with fresh local fillings", "It takes ten days to freeze", "It is sold only in museums"],
                        "correctIndex": 1,
                        "explanationVi": "Tác giả viết người Việt đã sáng tạo 'blend global baking with local freshness'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-write-7".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "Movie or Music Review: Why Teens Love It".into(),
            title_vi: "Viết đoạn Review ngắn về Bộ phim hoặc Bài hát yêu thích".into(),
            cefr: "A2 / B1".into(),
            topic: "Music & Cinema".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "promptEn": "Write a paragraph (70–110 words) reviewing an inspiring movie, animation, or song for your school magazine. Mention the main theme, what moved you most, and who should watch/listen to it.",
                "promptVi": "Viết đoạn văn 70–110 từ giới thiệu một bộ phim hoặc bài hát truyền cảm hứng cho tạp chí trường: nội dung chính là gì, điều gì khiến bạn ấn tượng nhất và ai nên thưởng thức.",
                "wordBank": ["inspiring", "soundtrack", "character", "message", "recommend", "memorable", "friendship", "courage"],
                "starterTemplate": "For our school magazine, I highly recommend the animated film 'Inside Out' because it turns teenage feelings into memorable characters. Its lively soundtrack and honest message teach us that even sadness helps friends understand one another.",
                "minWords": 45,
                "maxWords": 135
            }),
        },
        LessonRecord {
            id: "c2-write-8".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "Stay Smart & Kind Online: Tips for Classmates".into(),
            title_vi: "Viết đoạn ngắn chia sẻ Bí quyết Dùng mạng An toàn & Văn minh".into(),
            cefr: "B1".into(),
            topic: "Digital Citizenship".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "promptEn": "Write a paragraph (75–115 words) advising middle-school peers on two habits for staying safe and kind online (privacy settings, thinking before commenting, or verifying news).",
                "promptVi": "Viết đoạn 75–115 từ chia sẻ với bạn cùng lớp 2 thói quen giúp giữ an toàn và ứng xử văn minh trên mạng (bảo mật thông tin, bình luận tích cực, kiểm chứng tin tức).",
                "wordBank": ["privacy", "respectful", "verify", "password", "comment", "stranger", "digital", "trustworthy"],
                "starterTemplate": "Using social media responsibly starts with two everyday habits. First, we should protect our privacy by keeping personal phone numbers hidden and checking strong passwords regularly. Second, always pause to write respectful comments instead of spreading rumors.",
                "minWords": 45,
                "maxWords": 140
            }),
        },
        LessonRecord {
            id: "c2-roleplay-8".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Recommending Vietnamese Street Food to an Exchange Student".into(),
            title_vi: "Giới thiệu Ẩm thực Đường phố Việt cho Bạn Quốc tế".into(),
            cefr: "A2 / B1".into(),
            topic: "Food & Culture Exchange".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Curious Exchange Buddy (Sam from Australia)",
                "voiceRole": "peer",
                "openingEn": "Hey! It's my first weekend in Vietnam and everything smells amazing! Can you recommend one must-try local street dish and tell me what's inside it?",
                "openingVi": "Này bạn! Đây là cuối tuần đầu tiên mình ở Việt Nam và món nào ngửi cũng thơm nức mũi! Bạn gợi ý giúp mình một món ăn đường phố nhất định phải thử và trong đó có gì nhé?",
                "goals": [
                    "Gợi ý ít nhất 1 món ngon Việt Nam (Phở, Bánh mì, Bún chả, Gỏi cuốn...)",
                    "Mô tả thành phần nguyên liệu & hương vị bằng tiếng Anh dễ hiểu",
                    "Hỏi xem bạn có ăn được rau thơm/ớt hay bị dị ứng món gì không"
                ],
                "starterHints": [
                    { "en": "You must try crispy banh mi! Inside, there is warm bread, grilled meat, pickled carrots, and fresh herbs.", "vi": "Bạn nhất định phải thử bánh mì giòn! Bên trong có bánh ấm, thịt nướng, đồ chua và rau thơm tươi." },
                    { "en": "I recommend hot beef pho—do you like spicy chili or do you prefer mild flavors?", "vi": "Mình gợi ý phở bò nóng — bạn thích ăn ớt cay hay thích vị thanh nhẹ?" }
                ]
            }),
        },
        LessonRecord {
            id: "c2-listen-9".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "First Aid Basics & School Safety Drills".into(),
            title_vi: "Kỹ năng Sơ cứu Cơ bản & An toàn Trường học".into(),
            cefr: "A2 / B1".into(),
            topic: "Safety & Life Skills".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "script": "Knowing simple first aid helps middle-schoolers stay calm during minor sports accidents. If a classmate scrapes their knee on the courtyard, first rinse the cut gently with clean running water before applying a sterile bandage. For a sudden nosebleed, sit upright and lean slightly forward rather than tilting your head backward, and always alert the school nurse right away.",
                "translationVi": "Biết sơ cứu đơn giản giúp học sinh THCS bình tĩnh khi gặp tai nạn thể thao nhẹ. Nếu bạn cùng lớp bị trầy đầu gối ngoài sân, đầu tiên hãy rửa nhẹ vết xước dưới vòi nước sạch trước khi dán băng vô trùng. Nếu bị chảy máu cam đột ngột, hãy ngồi thẳng và hơi cúi người về phía trước thay vì ngửa cổ ra sau, đồng thời báo ngay cho cô y tế trường.",
                "recommendedSpeed": 0.95,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What is the FIRST step for a scraped knee?",
                        "options": ["Put ice directly on the cut", "Rinse gently with clean running water", "Run back to class", "Cover with dusty tape"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe dặn rõ: 'first rinse the cut gently with clean running water'."
                    },
                    {
                        "type": "mcq",
                        "question": "During a nosebleed, how should a student sit?",
                        "options": ["Tilt the head far backward", "Sit upright and lean slightly forward", "Lie flat on the floor", "Jump quickly"],
                        "correctIndex": 1,
                        "explanationVi": "Hướng dẫn nêu: 'sit upright and lean slightly forward'."
                    }
                ],
                "fillBlank": {
                    "sentence": "First rinse the cut gently with clean running ______ before bandaging.",
                    "answer": "water",
                    "hintVi": "Nước sạch"
                },
                "dictation": "Knowing simple first aid helps students stay calm."
            }),
        },
        LessonRecord {
            id: "c2-listen-10".into(),
            school_level: "cap2".into(),
            skill: "listening".into(),
            title: "Weekend Community Volunteering & Book Drives".into(),
            title_vi: "Hoạt động Tình nguyện Cộng đồng & Quyên góp Sách cuối tuần".into(),
            cefr: "B1".into(),
            topic: "Community Volunteering".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "script": "Last Saturday morning, thirty eighth-graders organized a neighborhood book drive at Youth Park. Within three hours, local families donated over four hundred storybooks and science encyclopedias for rural primary schools. Each volunteer sorted boxes by reading level and wrote warm encouraging sticky notes inside the front covers so young readers feel excited opening every book.",
                "translationVi": "Sáng thứ Bảy vừa rồi, ba mươi học sinh lớp 8 đã tổ chức ngày hội quyên góp sách cộng đồng tại Công viên Tuổi Trẻ. Chỉ trong ba tiếng, các gia đình khu phố đã tặng hơn bốn trăm cuốn truyện và bách khoa khoa học cho trường tiểu học vùng xa. Mỗi tình nguyện viên phân loại thùng sách theo trình độ đọc và viết những mẩu giấy nhắn động viên ấm áp ở bìa trong để các em nhỏ háo hức khi mở sách.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "How many books did local families donate in three hours?",
                        "options": ["About 30", "Over 400", "Exactly 100", "Nearly 50"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn nghe nêu rõ: 'donated over four hundred storybooks and science encyclopedias'."
                    },
                    {
                        "type": "mcq",
                        "question": "Why did volunteers stick warm notes inside the front covers?",
                        "options": ["To hide torn pages", "To help young readers feel excited", "To list book prices", "To mark their own names"],
                        "correctIndex": 1,
                        "explanationVi": "Tình nguyện viên viết lời nhắn 'so young readers feel excited opening every book'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Volunteers sorted boxes by reading ______ for rural schools.",
                    "answer": "level",
                    "hintVi": "Trình độ"
                },
                "dictation": "Each volunteer sorted boxes by reading level."
            }),
        },
        LessonRecord {
            id: "c2-speak-9".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "STEM Showcase: Presenting a Science Fair Poster".into(),
            title_vi: "Thuyết trình Poster Khoa học STEM bằng tiếng Anh".into(),
            cefr: "A2 / B1".into(),
            topic: "STEM Presentation".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Good morning judges! Our STEM poster explores solar-powered classroom rainwater filters.",
                        "ipa": "/ɡʊd ˈmɔːrnɪŋ dʒʌdʒɪz aʊər stem ˈpoʊstər ɪkˈsplɔːrz ˈsoʊlərˈpaʊərd ˈklɑːsruːm ˈreɪnwɔːtər ˈfɪltərz/",
                        "meaningVi": "Chào buổi sáng ban giám khảo! Poster STEM của nhóm em khám phá bộ lọc nước mưa chạy năng lượng mặt trời cho lớp học.",
                        "focusTipVi": "Bật rõ đuôi số nhiều /ɪz/ ở 'judges' và /z/ ở 'explores, filters'."
                    },
                    {
                        "text": "As illustrated in Chart Two, turbidity dropped by eighty percent after two filtration layers.",
                        "ipa": "/æz ˈɪləstreɪtɪd ɪn tʃɑːrt tuː tɜːrˈbɪdəti drɒpt baɪ ˈeɪti pərˈsent ˈɑːftər tuː fɪlˈtreɪʃən ˈleɪərz/",
                        "meaningVi": "Như minh họa ở Biểu đồ 2, độ đục đã giảm 80% sau hai lớp lọc.",
                        "focusTipVi": "Đuôi '-ed' sau /t/ ('illustrated') đọc thành /ɪd/, còn sau /p/ ('dropped') đọc nhẹ /t/."
                    },
                    {
                        "text": "Thank you for listening—we warmly welcome your questions and feedback!",
                        "ipa": "/θæŋk juː fɔːr ˈlɪsənɪŋ wi ˈwɔːrmli ˈwelkəm jʊər ˈkwestʃənz ænd ˈfiːdbæk/",
                        "meaningVi": "Cảm ơn thầy cô đã lắng nghe — nhóm em rất mong nhận câu hỏi và góp ý ạ!",
                        "focusTipVi": "Đọc dứt khoát từ 'questions' (/ˈkwestʃənz/) với âm /z/ cuối."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-speak-10".into(),
            school_level: "cap2".into(),
            skill: "speaking".into(),
            title: "Connected Speech: Natural Linking & Rhythm".into(),
            title_vi: "Giao tiếp tự nhiên: Luyện Nối âm & Nhịp điệu Câu".into(),
            cefr: "B1".into(),
            topic: "Fluency & Linking".into(),
            duration_minutes: 7,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Check_it_out! Let's_organize a clean_up_event at_our neighborhood park.",
                        "ipa": "/tʃek ɪt aʊt lets ˈɔːrɡənaɪz ə ˈkliːnʌp ɪˈvent æt ˈaʊər ˈneɪbərhʊd pɑːrk/",
                        "meaningVi": "Xem thử nè! Hãy cùng tổ chức một buổi dọn sạch công viên khu phố tụi mình nhé.",
                        "focusTipVi": "Luyện nói liền mượt cụm 'check it out' (/tʃekɪtaʊt/) và 'clean-up event'."
                    },
                    {
                        "text": "Could_you pick_up extra paper_on your way_in?",
                        "ipa": "/kʊdʒuː pɪk ʌp ˈekstrə ˈpeɪpər ɒn jʊər weɪ ɪn/",
                        "meaningVi": "Bạn tiện đường vào cầm giúp mình thêm giấy được không?",
                        "focusTipVi": "Cụm 'Could you' tự nhiên nối êm gần âm /kʊdʒuː/, còn 'pick up' nối âm /k/ sang /ʌ/."
                    },
                    {
                        "text": "Put_on a kind smile and_encourage everyone_around you!",
                        "ipa": "/pʊt ɒn ə kaɪnd smaɪl ænd ɪnˈkʌrɪdʒ ˈevriwʌn əˈraʊnd juː/",
                        "meaningVi": "Hãy nở nụ cười thân thiện và khích lệ mọi người xung quanh bạn nhé!",
                        "focusTipVi": "Nối phụ âm sang nguyên âm ở 'put on' và 'everyone around'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-9".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Paper Books vs. E-Books: How Teen Readers Choose".into(),
            title_vi: "Sách giấy hay Sách điện tử: Học sinh THCS chọn thế nào?".into(),
            cefr: "A2 / B1".into(),
            topic: "Reading Habits".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "Ask any eighth-grade book club whether paper books or e-books are better, and you will spark a lively discussion! Supporters of printed novels love turning crisp pages, highlighting favorite quotes with colored pens, and giving their eyes a break from glowing screens before sleep. Meanwhile, e-book fans praise lightweight tablets that store hundreds of dictionaries and adjust font sizes instantly during bus commutes. Ultimately, the smartest habit isn't picking one format forever—it's choosing whichever format helps you focus deeply every day.",
                "translationVi": "Hãy thử hỏi bất kỳ câu lạc bộ đọc sách lớp 8 nào xem sách giấy hay sách điện tử tốt hơn, bạn sẽ châm ngòi cho một cuộc thảo luận sôi nổi! Người ủng hộ sách in thích cảm giác lật từng trang giấy thơm, tô đậm câu trích dẫn bằng bút màu và cho mắt nghỉ ngơi khỏi màn hình trước giờ ngủ. Trong khi đó, người mê e-book khen máy đọc nhẹ tênh chứa hàng trăm từ điển và chỉnh cỡ chữ tức thì khi đi xe buýt. Cuối cùng, thói quen khôn ngoan không phải chọn cố định một định dạng mãi mãi — mà là chọn định dạng giúp bạn tập trung đọc sâu mỗi ngày.",
                "glossary": {
                    "spark": { "phonetic": "/spɑːrk/", "partOfSpeech": "verb", "meaningVi": "khơi nguồn, châm ngòi", "explanationVi": "Làm bùng lên một cuộc thảo luận hoặc ý tưởng mới.", "exampleEn": "That question sparked a thoughtful debate.", "exampleVi": "Câu hỏi đó đã khơi nguồn một cuộc tranh luận sâu sắc." },
                    "crisp": { "phonetic": "/krɪsp/", "partOfSpeech": "adjective", "meaningVi": "mới cứng, sắc nét", "explanationVi": "Trang giấy phẳng phiu mới mở hoặc cảm giác rõ nét.", "exampleEn": "Readers enjoy the feel of crisp paper pages.", "exampleVi": "Độc giả thích cảm giác những trang giấy mới sắc nét." },
                    "lightweight": { "phonetic": "/ˈlaɪtweɪt/", "partOfSpeech": "adjective", "meaningVi": "nhẹ tênh, gọn nhẹ", "explanationVi": "Có trọng lượng rất nhẹ, dễ mang theo trong balo.", "exampleEn": "An e-reader is lightweight for long trips.", "exampleVi": "Máy đọc sách rất gọn nhẹ cho các chuyến đi dài." },
                    "ultimately": { "phonetic": "/ˈʌltɪmətli/", "partOfSpeech": "adverb", "meaningVi": "cuối cùng thì, xét cho cùng", "explanationVi": "Tổng kết điều cốt lõi nhất sau khi cân nhắc các mặt.", "exampleEn": "Ultimately, reading daily matters most.", "exampleVi": "Xét cho cùng, việc đọc mỗi ngày là quan trọng nhất." }
                },
                "questions": [
                    {
                        "question": "What benefit of printed books is mentioned before bedtime?",
                        "options": ["Built-in audio playback", "Giving eyes a break from glowing screens", "Storing 500 books in one pocket", "Automatic font resizing"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc nêu rõ: 'giving their eyes a break from glowing screens before sleep'."
                    },
                    {
                        "question": "According to the author, what is the smartest reading habit?",
                        "options": ["Banning all tablets", "Picking whichever format helps you focus deeply daily", "Reading only during bus rides", "Never highlighting quotes"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối khẳng định hãy chọn bất kỳ định dạng nào giúp bạn tập trung đọc sâu mỗi ngày."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-read-10".into(),
            school_level: "cap2".into(),
            skill: "reading".into(),
            title: "Youth Eco-Volunteers Turning Plastic into Planters".into(),
            title_vi: "Dự án Học sinh Biến Rác Nhựa Thành Chậu Cây Sân Trường".into(),
            cefr: "B1".into(),
            topic: "Volunteering & Eco Projects".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "passage": "In Da Nang, a volunteer squad of middle-schoolers turned an empty rooftop corner into a thriving herb garden without buying expensive pots. Collecting washed milk cartons and sturdy plastic jugs from the school canteen, students painted cheerful animal faces on each container and planted basil, mint, and cherry tomatoes. Teachers now hold biology observations right on the rooftop, proving that small creative actions inspire whole communities.",
                "translationVi": "Tại Đà Nẵng, một đội tình nguyện học sinh THCS đã biến góc sân thượng trống thành vườn thảo mộc xanh tốt mà không cần mua chậu đắt tiền. Thu gom hộp sữa đã rửa sạch và can nhựa chắc chắn từ căng-tin trường, các bạn vẽ những khuôn mặt thú vui nhộn lên từng chậu rồi trồng húng quế, bạc hà và cà chua bi. Thầy cô nay tổ chức tiết quan sát sinh học ngay trên sân thượng, chứng minh những hành động sáng tạo nhỏ có thể truyền cảm hứng cho cả cộng đồng.",
                "glossary": {
                    "squad": { "phonetic": "/skwɒd/", "partOfSpeech": "noun", "meaningVi": "đội, nhóm nòng cốt", "explanationVi": "Nhóm bạn phối hợp cùng nhau thực hiện một mục tiêu chung.", "exampleEn": "Our eco squad waters plants every Tuesday.", "exampleVi": "Đội xanh của tụi mình tưới cây vào mỗi thứ Ba." },
                    "thriving": { "phonetic": "/ˈθraɪvɪŋ/", "partOfSpeech": "adjective", "meaningVi": "phát triển xanh tốt, hưng thịnh", "explanationVi": "Sinh trưởng khỏe mạnh và tràn đầy sức sống.", "exampleEn": "The school built a thriving herb garden.", "exampleVi": "Nhà trường đã xây dựng vườn thảo mộc xanh tốt." },
                    "sturdy": { "phonetic": "/ˈstɜːrdi/", "partOfSpeech": "adjective", "meaningVi": "chắc chắn, bền bỉ", "explanationVi": "Cứng cáp, chịu lực tốt và không dễ hỏng.", "exampleEn": "Sturdy plastic jugs hold soil well.", "exampleVi": "Can nhựa chắc chắn giữ đất trồng rất tốt." },
                    "observation": { "phonetic": "/ˌɒbzərˈveɪʃən/", "partOfSpeech": "noun", "meaningVi": "buổi quan sát thực tế", "explanationVi": "Việc theo dõi và ghi chép trực tiếp quá trình sinh trưởng.", "exampleEn": "Biology observations make science vivid.", "exampleVi": "Các tiết quan sát sinh học giúp môn khoa học sinh động." }
                },
                "questions": [
                    {
                        "question": "Where did the students collect containers for planting herbs?",
                        "options": ["From an online furniture store", "From the school canteen (milk cartons & plastic jugs)", "From the city museum", "From airport luggage"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn văn viết các bạn thu gom từ 'the school canteen'."
                    },
                    {
                        "question": "How do teachers use the rooftop garden today?",
                        "options": ["As a parking lot", "For biology observation lessons", "To sell sports shoes", "To store old chairs"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối nêu: 'Teachers now hold biology observations right on the rooftop'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c2-write-9".into(),
            school_level: "cap2".into(),
            skill: "writing".into(),
            title: "Action Plan: A Weekend School Volunteering Day".into(),
            title_vi: "Viết Kế hoạch Hoạt động Tình nguyện Cuối tuần ở Trường".into(),
            cefr: "B1".into(),
            topic: "Community Action Plan".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "promptEn": "Write a structured plan paragraph (80–120 words) proposing a Saturday volunteer activity at your school (book drive, green garden, or digital help for seniors). State the goal, needed supplies, and how tasks are divided.",
                "promptVi": "Viết đoạn 80–120 từ lập kế hoạch cho một ngày tình nguyện thứ Bảy ở trường (quyên góp sách, vườn cây xanh hoặc hỗ trợ kỹ năng số cho người cao tuổi): nêu mục tiêu, vật dụng cần và cách phân công.",
                "wordBank": ["volunteer", "goal", "organize", "supplies", "divide", "collaborate", "meaningful", "community"],
                "starterTemplate": "This Saturday morning, our class plans to organize a Green Library & Book Drive to collect 200 storybooks for rural students. We will divide into three small teams: collecting donations at the gate, sorting books by age level, and decorating cheerful bookmarks.",
                "minWords": 50,
                "maxWords": 145
            }),
        },
        LessonRecord {
            id: "c2-roleplay-9".into(),
            school_level: "cap2".into(),
            skill: "roleplay".into(),
            title: "Science Fair Judge Interview: Explaining Your Eco Project".into(),
            title_vi: "Thuyết trình Dự án Khoa học STEM trước Giám khảo".into(),
            cefr: "A2 / B1".into(),
            topic: "STEM Fair".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "persona": "Encouraging Science Fair Judge (Ms. Thu)",
                "voiceRole": "teacher",
                "openingEn": "Hello young scientist! Your recycled school project poster looks super neat. In thirty seconds, can you tell me what problem your invention solves and how it works?",
                "openingVi": "Chào nhà khoa học trẻ! Poster dự án tái chế của em trình bày gọn gàng quá. Trong 30 giây, em giới thiệu giúp cô sáng kiến này giải quyết vấn đề gì và hoạt động thế nào nhé?",
                "goals": [
                    "Giới thiệu tên dự án và vấn đề thực tế nó giải quyết",
                    "Giải thích ngắn gọn vật liệu hoặc cách thử nghiệm kết quả",
                    "Trả lời câu hỏi cải tiến tương lai và cảm ơn giám khảo"
                ],
                "starterHints": [
                    { "en": "Good morning! We built a solar rainwater filter using sand and charcoal to help water school plants cleanly.", "vi": "Em chào cô ạ! Nhóm em làm bộ lọc nước mưa năng lượng mặt trời dùng cát và than hoạt tính để tưới cây sạch." },
                    { "en": "Our test showed water turbidity dropped by eighty percent after two filtration stages.", "vi": "Thử nghiệm cho thấy độ đục của nước giảm 80% sau hai tầng lọc ạ." }
                ]
            }),
        },

        // ======================== CAP 3 (THPT, LOP 10-12) ========================"#,Target:"#,Target:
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
            id: "c3-listen-3".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Designing Net-Zero Sustainable Cities".into(),
            title_vi: "Thiết kế Đô thị Bền vững & Giao thông Net-Zero".into(),
            cefr: "B1 / B2".into(),
            topic: "Urban Sustainability".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "Rapid urbanization challenges megacities to cut greenhouse emissions while accommodating growing populations. Forward-thinking urban planners integrate walkable green corridors, electrified mass transit, and permeable pavements that absorb heavy monsoon rainfall. Ultimately, sustainable cities thrive when public policies reward energy-efficient buildings and active community participation.",
                "translationVi": "Đô thị hóa nhanh chóng đặt ra thách thức cho các siêu đô thị trong việc cắt giảm khí thải nhà kính đồng thời đáp ứng dân số tăng trưởng. Các nhà quy hoạch đô thị tiên phong kết hợp hành lang xanh dành cho người đi bộ, hệ thống giao thông công cộng chạy điện và mặt đường thấm nước giúp hấp thụ mưa lớn mùa gió mùa. Sau cùng, đô thị bền vững phát triển mạnh khi chính sách công khuyến khích tòa nhà tiết kiệm năng lượng và sự chung tay của cộng đồng.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "Why do planners install permeable pavements in sustainable cities?",
                        "options": ["To speed up highway racing", "To absorb heavy monsoon rainfall", "To replace public parks", "To store plastic waste"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nêu rõ: 'permeable pavements that absorb heavy monsoon rainfall' (thấm nước mưa lớn)."
                    },
                    {
                        "type": "mcq",
                        "question": "What two elements help sustainable cities thrive ultimately?",
                        "options": ["Private garages and higher fuel prices", "Energy-efficient policies and community participation", "Taller fences and extra lanes", "Ignoring climate projections"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối khẳng định: 'public policies reward energy-efficient buildings and active community participation'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Planners integrate walkable green corridors and electrified ______ transit.",
                    "answer": "mass",
                    "hintVi": "Giao thông công cộng khối lượng lớn (mass transit)"
                },
                "dictation": "Rapid urbanization challenges megacities to cut greenhouse emissions."
            }),
        },
        LessonRecord {
            id: "c3-listen-4".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Managing Your Digital Footprint & Cybersecurity".into(),
            title_vi: "Quản lý Dấu chân số & An toàn Không gian mạng".into(),
            cefr: "B2".into(),
            topic: "Digital Citizenship".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "Every photo, comment, and search query contributes to your permanent digital footprint, which future universities or employers may review. Cybersecurity specialists urge teenagers to enable two-factor authentication, verify suspicious links before clicking, and share thoughtful reflections rather than impulsive posts. Digital literacy empowers young citizens to protect both their privacy and reputation.",
                "translationVi": "Mỗi bức ảnh, bình luận và lượt tìm kiếm đều góp phần tạo nên dấu chân số lâu dài mà các trường đại học hoặc nhà tuyển dụng tương lai có thể xem xét. Các chuyên gia an ninh mạng khuyến nghị thanh thiếu niên bật xác thực hai lớp, kiểm tra kỹ đường dẫn đáng ngờ trước khi nhấp và chia sẻ suy nghĩ chín chắn thay vì bài đăng bốc đồng. Năng lực số trao quyền cho công dân trẻ bảo vệ cả quyền riêng tư lẫn uy tín cá nhân.",
                "recommendedSpeed": 1.05,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "Why should students care about their digital footprint?",
                        "options": ["Because files delete every midnight", "Future universities or employers may review it", "Only gamers have digital footprints", "Wi-Fi routers erase old comments"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nhắc rõ: 'which future universities or employers may review'."
                    },
                    {
                        "type": "mcq",
                        "question": "Which security measure do specialists recommend?",
                        "options": ["Using '123456' on all accounts", "Enabling two-factor authentication", "Clicking every prize banner", "Posting personal home addresses"],
                        "correctIndex": 1,
                        "explanationVi": "Chuyên gia khuyên: 'enable two-factor authentication' (bật xác thực 2 yếu tố)."
                    }
                ],
                "fillBlank": {
                    "sentence": "Specialists urge teenagers to enable two-factor ______.",
                    "answer": "authentication",
                    "hintVi": "Xác thực (hai yếu tố)"
                },
                "dictation": "Digital literacy empowers young citizens to protect both privacy and reputation."
            }),
        },
        LessonRecord {
            id: "c3-speak-2".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Sentence Stress & Academic Hedging".into(),
            title_vi: "Nhấn trọng âm câu & Ngôn ngữ khách quan khi Thuyết trình".into(),
            cefr: "B1 / B2".into(),
            topic: "Presentations".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Research strongly suggests that renewable investment yields long-term savings.",
                        "ipa": "/rɪˈsɜːrtʃ ˈstrɒŋli səˈdʒests ðæt rɪˈnjuːəbəl ɪnˈvestmənt jiːldz lɒŋ tɜːrm ˈseɪvɪŋz/",
                        "meaningVi": "Nghiên cứu cho thấy mạnh mẽ rằng đầu tư năng lượng tái tạo mang lại tiết kiệm dài hạn.",
                        "focusTipVi": "Dùng 'strongly suggests' để trình bày luận điểm khách quan; nhấn vào 'strongly', 'renewable', 'long-term'."
                    },
                    {
                        "text": "While automation replaces routine tasks, human creativity remains indispensable.",
                        "ipa": "/waɪl ˌɔːtəˈmeɪʃən rɪˈpleɪsɪz ruːˈtiːn tɑːsks, ˈhjuːmən kriːeɪˈtɪvəti rɪˈmeɪnz ˌɪndɪˈspensəbəl/",
                        "meaningVi": "Trong khi tự động hóa thay thế tác vụ lặp lại, sức sáng tạo con người vẫn không thể thiếu.",
                        "focusTipVi": "Ngắt nhịp rõ ở dấu phẩy giữa vế tương phản và nhấn mạnh 'indispensable'."
                    },
                    {
                        "text": "Could we clarify how this digital archive preserves local folk songs?",
                        "ipa": "/kʊd wiː ˈklærəfaɪ haʊ ðɪs ˈdɪdʒɪtəl ˈɑːrkaɪv prɪˈzɜːrvz ˈloʊkəl foʊk sɒŋz/",
                        "meaningVi": "Chúng ta có thể làm rõ cách kho lưu trữ số này bảo tồn dân ca địa phương được không?",
                        "focusTipVi": "Phát âm 'archive' (/ˈɑːrkaɪv/, âm 'ch' đọc là /k/) thật chuẩn!"
                    },
                    {
                        "text": "In summary, balancing innovation with ethics ensures equitable progress.",
                        "ipa": "/ɪn ˈsʌməri, ˈbælənsɪŋ ˌɪnəˈveɪʃən wɪð ˈeθɪks ɪnˈʃʊrz ˈekwɪtəbəl ˈprɒɡres/",
                        "meaningVi": "Tóm lại, cân bằng đổi mới sáng tạo với đạo đức sẽ bảo đảm tiến bộ công bằng.",
                        "focusTipVi": "Mở đầu bằng nhịp chậm rõ ở 'In summary,' để người nghe chú ý câu kết luận."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-speak-3".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Structured Rebuttal & Debate Fluency".into(),
            title_vi: "Phản biện học thuật mạch lạc & Ngữ điệu Tranh biện".into(),
            cefr: "B2".into(),
            topic: "Academic Debate".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "I acknowledge your concern regarding screen fatigue; however, curated AI feedback accelerates mastery.",
                        "ipa": "/aɪ əkˈnɒlɪdʒ jʊər kənˈsɜːrn rɪˈɡɑːrdɪŋ skriːn fəˈtiːɡ; haʊˈevər, kjʊəˈreɪtɪd eɪˈaɪ ˈfiːdbæk əkˈseləreɪts ˈmɑːstəri/",
                        "meaningVi": "Tôi ghi nhận lo ngại của bạn về mỏi mắt trước màn hình; tuy nhiên, phản hồi AI chọn lọc giúp tăng tốc làm chủ kiến thức.",
                        "focusTipVi": "Mở phản biện lịch sự bằng cách công nhận đối phương ('acknowledge'), nhấn vào 'however'."
                    },
                    {
                        "text": "Rather than banning smartphones altogether, schools ought to cultivate critical media literacy.",
                        "ipa": "/ˈrɑːðər ðæn ˈbænɪŋ ˈsmɑːrtfoʊnz ˌɔːltəˈɡeðər, skuːlz ɔːt tə ˈkʌltɪveɪt ˈkrɪtɪkəl ˈmiːdiə ˈlɪtərəsi/",
                        "meaningVi": "Thay vì cấm hoàn toàn điện thoại thông minh, nhà trường nên bồi dưỡng năng lực truyền thông phản biện.",
                        "focusTipVi": "Nhịp điệu dứt khoát ở 'Rather than...' và 'cultivate critical'."
                    },
                    {
                        "text": "Empirical evidence demonstrates that green urban corridors lower neighborhood temperatures significantly.",
                        "ipa": "/ɪmˈpɪrɪkəl ˈevɪdəns ˈdemənstreɪts ðæt ɡriːn ˈɜːrbən ˈkɒrɪdɔːrz ˈloʊər ˈneɪbərhʊd ˈtemprətʃərz sɪɡˈnɪfɪkəntli/",
                        "meaningVi": "Bằng chứng thực nghiệm chứng minh hành lang xanh đô thị làm giảm nhiệt độ khu dân cư đáng kể.",
                        "focusTipVi": "Chú ý trọng âm 'em-PI-ri-cal' (âm 2) và 'sig-NI-fi-cant-ly' (âm 2)."
                    },
                    {
                        "text": "Consequently, preventative privacy education outweighs reactive regulation alone.",
                        "ipa": "/ˈkɒnsɪkwəntli, prɪˈventətɪv ˈpraɪvəsi ˌedʒuˈkeɪʃən ˌaʊtˈweɪz riˈæktɪv ˌreɡjəˈleɪʃən əˈloʊn/",
                        "meaningVi": "Hệ quả là, giáo dục phòng ngừa về quyền riêng tư hiệu quả hơn chỉ ban hành quy định xử lý sau sự cố.",
                        "focusTipVi": "Tạo sự tương phản rõ giữa cặp từ 'preventative' và 'reactive'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-speak-4".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Global Citizenship & Heritage Preservation".into(),
            title_vi: "Trình bày quan điểm: Công dân Toàn cầu & Bảo tồn Di sản".into(),
            cefr: "B1 / B2".into(),
            topic: "Global Citizenship".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Being a global citizen begins with understanding and respecting our indigenous heritage.",
                        "ipa": "/ˈbiːɪŋ ə ˈɡloʊbəl ˈsɪtɪzən bɪˈɡɪnz wɪð ˌʌndərˈstændɪŋ ænd rɪˈspektɪŋ ˈaʊər ɪnˈdɪdʒənəs ˈherɪtɪdʒ/",
                        "meaningVi": "Trở thành công dân toàn cầu bắt đầu từ việc thấu hiểu và trân trọng di sản bản địa của chính mình.",
                        "focusTipVi": "Nhấn trọng âm chính xác ở 'in-DI-ge-nous' (/ɪnˈdɪdʒənəs/, âm 2)."
                    },
                    {
                        "text": "Youth volunteers bridge cross-cultural gaps through collaborative heritage storytelling.",
                        "ipa": "/juːθ ˌvɒlənˈtɪərz brɪdʒ ˌkrɒsˈkʌltʃərəl ɡæps θruː kəˈlæbərətɪv ˈherɪtɪdʒ ˈstɔːritelɪŋ/",
                        "meaningVi": "Tình nguyện viên trẻ kết nối khoảng cách liên văn hóa thông qua hợp tác kể chuyện di sản.",
                        "focusTipVi": "Phát âm đủ /θ/ ở 'Youth' và 'through', tránh đọc thành /t/."
                    },
                    {
                        "text": "Tourism revenue should directly empower artisans who safeguard centuries-old crafts.",
                        "ipa": "/ˈtʊərɪzəm ˈrevənjuː ʃʊd daɪˈrektli ɪmˈpaʊər ˈɑːrtɪzænz huː ˈseɪfɡɑːrd ˈsentʃəriz oʊld krɑːfts/",
                        "meaningVi": "Nguồn thu du lịch cần trực tiếp trao quyền cho các nghệ nhân gìn giữ nghề thủ công hàng thế kỷ.",
                        "focusTipVi": "Đọc 'revenue' (/ˈrevənjuː/) nhấn âm 1 và bật rõ cụm cuối 'crafts'."
                    },
                    {
                        "text": "By sharing authentic local narratives online, Vietnamese students inspire global empathy.",
                        "ipa": "/baɪ ˈʃeərɪŋ ɔːˈθentɪk ˈloʊkəl ˈnærətɪvz ˈɒnlaɪn, ˌviːetnəˈmiːz ˈstjuːdənts ɪnˈspaɪər ˈɡloʊbəl ˈempəθi/",
                        "meaningVi": "Bằng cách chia sẻ câu chuyện địa phương chân thực trên mạng, học sinh Việt Nam truyền cảm hứng thấu cảm toàn cầu.",
                        "focusTipVi": "Bật rõ 'authentic' (/ɔːˈθentɪk/) và nhấn đều cụm danh từ 'global empathy'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-2".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Future Careers in the Age of AI & Automation".into(),
            title_vi: "Nghề nghiệp Tương lai trong Kỷ nguyên AI & Tự động hóa".into(),
            cefr: "B1 / B2".into(),
            topic: "Future Careers & AI".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "As artificial intelligence automates repetitive data entry and routine coding, labor economists predict a decisive shift toward hybrid skill sets. Future professionals—whether doctors, architects, or teachers—will collaborate with AI copilots rather than compete against them. Consequently, uniquely human capacities such as ethical judgment, cross-disciplinary problem framing, and empathetic persuasion will command the highest value across evolving industries.",
                "translationVi": "Khi trí tuệ nhân tạo tự động hóa việc nhập liệu lặp lại và lập trình cơ bản, các nhà kinh tế lao động dự báo sự dịch chuyển rõ rệt sang nhóm kỹ năng lai ghép. Chuyên gia tương lai—dù là bác sĩ, kiến trúc sư hay giáo viên—sẽ cộng tác cùng trợ lý AI thay vì cạnh tranh trực tiếp với chúng. Hệ quả là, những năng lực đặc trưng của con người như phán đoán đạo đức, đặt đúng bài toán liên ngành và thuyết phục bằng sự thấu cảm sẽ nắm giữ giá trị cao nhất.",
                "glossary": {
                    "repetitive": { "phonetic": "/rɪˈpetətɪv/", "partOfSpeech": "adjective", "meaningVi": "lặp đi lặp lại", "explanationVi": "Lặp lại nhiều lần theo cùng một khuôn mẫu đơn điệu.", "exampleEn": "Software automates repetitive office reports.", "exampleVi": "Phần mềm tự động hóa các báo cáo văn phòng lặp lại." },
                    "collaborate": { "phonetic": "/kəˈlæbəreɪt/", "partOfSpeech": "verb", "meaningVi": "cộng tác, phối hợp", "explanationVi": "Cùng làm việc với người khác hoặc công cụ để đạt mục tiêu chung.", "exampleEn": "Engineers collaborate with designers on every prototype.", "exampleVi": "Kỹ sư cộng tác với nhà thiết kế trên từng nguyên mẫu." },
                    "ethical judgment": { "phonetic": "/ˈeθɪkəl ˈdʒʌdʒmənt/", "partOfSpeech": "noun phrase", "meaningVi": "phán đoán đạo đức", "explanationVi": "Khả năng đánh giá đúng sai, công bằng và tác động xã hội của một quyết định.", "exampleEn": "Medical AI still relies on doctors' ethical judgment.", "exampleVi": "AI y tế vẫn cần phán đoán đạo đức của bác sĩ." },
                    "cross-disciplinary": { "phonetic": "/ˌkrɒs ˈdɪsɪplɪnəri/", "partOfSpeech": "adjective", "meaningVi": "liên ngành", "explanationVi": "Kết hợp kiến thức và phương pháp từ nhiều lĩnh vực khác nhau.", "exampleEn": "Climate solutions demand cross-disciplinary teamwork.", "exampleVi": "Giải pháp khí hậu đòi hỏi làm việc nhóm liên ngành." },
                    "empathy": { "phonetic": "/ˈempəθi/", "partOfSpeech": "noun", "meaningVi": "sự thấu cảm", "explanationVi": "Khả năng thấu hiểu và chia sẻ cảm xúc từ góc nhìn của người khác.", "exampleEn": "Great teachers lead with patience and empathy.", "exampleVi": "Người thầy giỏi dẫn dắt bằng sự kiên nhẫn và thấu cảm." }
                },
                "questions": [
                    {
                        "question": "According to the passage, how will future professionals interact with AI?",
                        "options": ["They will ban AI from hospitals", "They will collaborate with AI copilots", "They will only perform repetitive data entry", "They will stop learning new skills"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn văn viết: 'will collaborate with AI copilots rather than compete against them'."
                    },
                    {
                        "question": "Which human capability is predicted to remain highly valuable?",
                        "options": ["Manual typing speed", "Ethical judgment and empathetic persuasion", "Memorizing phone directories", "Avoiding teamwork"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối liệt kê: 'ethical judgment, cross-disciplinary problem framing, and empathetic persuasion'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-3".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Sponge Cities: Nature-Based Urban Resilience".into(),
            title_vi: "Thành phố Bọt biển: Đô thị Bền vững Thuận Tự nhiên".into(),
            cefr: "B2".into(),
            topic: "Sustainable Cities".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "For decades, conventional cities relied on concrete drains to flush stormwater away as fast as possible, leaving streets flooded during intense downpours and dry during droughts. By contrast, the 'sponge city' model replaces impermeable asphalt with bioswales, restored wetlands, and rooftop gardens. Rather than fighting water, these nature-based infrastructures soak up rainfall like a giant sponge, filtering pollutants and replenishing underground aquifers.",
                "translationVi": "Trong nhiều thập kỷ, các đô thị truyền thống phụ thuộc vào cống bê tông để thoát nước mưa càng nhanh càng tốt, khiến đường phố vẫn ngập trong mưa lớn và khô hạn vào mùa nắng. Trái lại, mô hình 'thành phố bọt biển' thay thế mặt nhựa đường không thấm bằng mương sinh học, vùng đất ngập nước phục hồi và vườn mái. Thay vì đối đầu với dòng nước, hạ tầng thuận tự nhiên thấm hút nước mưa như miếng bọt biển khổng lồ, lọc chất ô nhiễm và bổ cập tầng nước ngầm.",
                "glossary": {
                    "conventional": { "phonetic": "/kənˈvenʃənəl/", "partOfSpeech": "adjective", "meaningVi": "truyền thống, theo lối cũ", "explanationVi": "Theo cách thông thường được áp dụng từ lâu.", "exampleEn": "Conventional drains struggle during extreme storms.", "exampleVi": "Hệ thống cống kiểu cũ gặp khó khi bão lớn." },
                    "impermeable": { "phonetic": "/ɪmˈpɜːrmiəbəl/", "partOfSpeech": "adjective", "meaningVi": "không thấm (nước/chất lỏng)", "explanationVi": "Ngăn không cho nước hoặc không khí xuyên qua bề mặt.", "exampleEn": "Impermeable concrete prevents rain from reaching soil.", "exampleVi": "Bê tông không thấm ngăn nước mưa ngấm xuống đất." },
                    "resilience": { "phonetic": "/rɪˈzɪliəns/", "partOfSpeech": "noun", "meaningVi": "khả năng chống chịu và phục hồi", "explanationVi": "Sức bật giúp con người hay đô thị thích ứng và phục hồi sau biến cố.", "exampleEn": "Urban wetlands strengthen flood resilience.", "exampleVi": "Đất ngập nước đô thị tăng cường sức chống chịu ngập lụt." },
                    "pollutant": { "phonetic": "/pəˈluːtənt/", "partOfSpeech": "noun", "meaningVi": "chất gây ô nhiễm", "explanationVi": "Chất độc hại làm bẩn không khí, nguồn nước hoặc đất.", "exampleEn": "Plant roots trap harmful runoff pollutants.", "exampleVi": "Rễ cây giữ lại các chất ô nhiễm trong nước chảy tràn." },
                    "replenish": { "phonetic": "/rɪˈplenɪʃ/", "partOfSpeech": "verb", "meaningVi": "bổ cập, làm đầy lại", "explanationVi": "Khôi phục lại lượng tài nguyên đã tiêu hao.", "exampleEn": "Permeable parks help replenish groundwater.", "exampleVi": "Công viên thấm nước giúp bổ cập nước ngầm." }
                },
                "questions": [
                    {
                        "question": "What drawback of conventional concrete drains is mentioned?",
                        "options": ["They cost zero to maintain", "Cities still flood in storms and dry out in droughts", "They create rooftop gardens automatically", "They attract too many wetlands"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu nêu: 'leaving streets flooded during intense downpours and dry during droughts'."
                    },
                    {
                        "question": "How do sponge cities treat stormwater differently?",
                        "options": ["They pump it away quickly without filtering", "They absorb, filter, and use it to replenish underground water", "They cover every park with asphalt", "They prohibit all rainfall gardens"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối giải thích hạ tầng bọt biển: 'soak up rainfall... filtering pollutants and replenishing underground aquifers'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-4".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Digital Archiving & Youth Heritage Stewardship".into(),
            title_vi: "Số hóa Di sản Văn hóa & Vai trò Giới trẻ".into(),
            cefr: "B1 / B2".into(),
            topic: "Heritage & Technology".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "Intangible cultural heritage—from Quan Ho folk melodies to traditional lacquer craftsmanship—faces fading transmission when master artisans grow older. Increasingly, Vietnamese high school volunteers partner with museums to record high-resolution 3D scans, subtitle bilingual oral histories, and publish interactive virtual tours. Far from replacing real-world appreciation, thoughtful digitization widens global access and inspires younger generations to safeguard living traditions.",
                "translationVi": "Di sản văn hóa phi vật thể—từ làn điệu dân ca Quan họ đến nghề sơn mài truyền thống—đối mặt nguy cơ mai một truyền nghề khi các nghệ nhân lớn tuổi dần. Ngày càng nhiều tình nguyện viên THPT Việt Nam phối hợp cùng bảo tàng quay quét 3D độ phân giải cao, làm phụ đề song ngữ cho ký ức truyền miệng và xuất bản tour tham quan ảo tương tác. Không hề thay thế trải nghiệm thực tế, số hóa tinh tế mở rộng khả năng tiếp cận toàn cầu và truyền cảm hứng cho thế hệ trẻ gìn giữ truyền thống sống.",
                "glossary": {
                    "intangible": { "phonetic": "/ɪnˈtændʒəbəl/", "partOfSpeech": "adjective", "meaningVi": "phi vật thể (vô hình)", "explanationVi": "Giá trị văn hóa tinh thần như âm nhạc, lễ hội, tri thức dân gian không cầm nắm vật lý được.", "exampleEn": "Quan Ho singing is UNESCO intangible heritage.", "exampleVi": "Dân ca Quan họ là di sản phi vật thể UNESCO." },
                    "artisan": { "phonetic": "/ˈɑːrtɪzæn/", "partOfSpeech": "noun", "meaningVi": "nghệ nhân", "explanationVi": "Người thợ thủ công bậc thầy có kỹ năng truyền thống điêu luyện.", "exampleEn": "Master artisans train apprentices patiently.", "exampleVi": "Các nghệ nhân bậc thầy kiên nhẫn dạy học trò." },
                    "oral history": { "phonetic": "/ˈɔːrəl ˈhɪstəri/", "partOfSpeech": "noun phrase", "meaningVi": "lịch sử truyền miệng", "explanationVi": "Lời kể trực tiếp về ký ức, nghề nghiệp và sự kiện quá khứ được ghi lại.", "exampleEn": "We interviewed elders to document local oral history.", "exampleVi": "Nhóm mình phỏng vấn người lớn tuổi để ghi chép lịch sử truyền miệng." },
                    "digitization": { "phonetic": "/ˌdɪdʒɪtaɪˈzeɪʃən/", "partOfSpeech": "noun", "meaningVi": "sự số hóa", "explanationVi": "Chuyển đổi hình ảnh, âm thanh, tài liệu vật lý sang định dạng dữ liệu số.", "exampleEn": "Digitization protects fragile ancient manuscripts.", "exampleVi": "Số hóa giúp bảo vệ các bản thảo cổ dễ hư hại." },
                    "safeguard": { "phonetic": "/ˈseɪfɡɑːrd/", "partOfSpeech": "verb", "meaningVi": "bảo vệ, gìn giữ", "explanationVi": "Bảo tồn an toàn trước nguy cơ thất truyền hoặc tổn hại.", "exampleEn": "Communities work together to safeguard heritage.", "exampleVi": "Cộng đồng chung tay gìn giữ di sản." }
                },
                "questions": [
                    {
                        "question": "How are high school volunteers helping preserve intangible heritage?",
                        "options": ["By tearing down old museums", "By creating 3D scans, bilingual subtitles, and virtual tours", "By replacing master artisans with robots", "By selling rare artifacts"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc nêu: 'record high-resolution 3D scans, subtitle bilingual oral histories, and publish interactive virtual tours'."
                    },
                    {
                        "question": "What is the author's view on digitizing cultural heritage?",
                        "options": ["It ruins real-world appreciation completely", "It expands access and motivates youth preservation", "It only works for modern pop music", "It eliminates local traditions"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối nêu rõ: 'thoughtful digitization widens global access and inspires younger generations to safeguard living traditions'."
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
            id: "c3-write-2".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Advantages & Disadvantages of Online Learning for High Schoolers".into(),
            title_vi: "Viết bài luận (150–230 từ): Ưu & Nhược điểm của Học trực tuyến".into(),
            cefr: "B1 / B2".into(),
            topic: "Education & Digital Life".into(),
            duration_minutes: 15,
            is_custom: false,
            content: json!({
                "promptEn": "Write an essay (150–230 words) examining the advantages and disadvantages of online learning platforms for high school students. Use clear topic sentences, balanced evidence, and a concise conclusion.",
                "promptVi": "Viết bài luận ngắn (150–230 từ) phân tích ưu và nhược điểm của học trực tuyến đối với học sinh THPT, có câu chủ đề rõ ràng và kết luận súc tích.",
                "wordBank": ["flexibility", "self-discipline", "on the one hand", "on the other hand", "screen fatigue", "collaborative", "in conclusion"],
                "starterTemplate": "Online learning platforms have reshaped how high school students prepare for exams and broaden their horizons. On the one hand, digital lessons provide unmatched flexibility and access to global resources...",
                "minWords": 100,
                "maxWords": 280
            }),
        },
        LessonRecord {
            id: "c3-write-3".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Problem & Solution: Mitigating Urban Traffic & Air Pollution".into(),
            title_vi: "Viết bài luận (150–230 từ): Giải pháp Ô nhiễm & Giao thông Đô thị".into(),
            cefr: "B2".into(),
            topic: "Environment & Cities".into(),
            duration_minutes: 16,
            is_custom: false,
            content: json!({
                "promptEn": "Write a Problem–Solution essay (150–230 words) explaining why big cities suffer from worsening traffic congestion and air pollution, and propose two realistic policy or community solutions.",
                "promptVi": "Viết bài luận Vấn đề – Giải pháp (150–230 từ) phân tích nguyên nhân ùn tắc giao thông và ô nhiễm không khí ở đô thị lớn, đồng thời đề xuất 2 giải pháp khả thi.",
                "wordBank": ["urbanization", "exhaust emissions", "mass transit", "viable measure", "incentivize", "sustainable", "consequently"],
                "starterTemplate": "Rapid urbanization in major Vietnamese cities has intensified both traffic congestion and fine-particle air pollution. A primary driver is over-dependence on private fuel vehicles coupled with limited public transit...",
                "minWords": 100,
                "maxWords": 290
            }),
        },
        LessonRecord {
            id: "c3-write-4".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Cybersecurity & Youth Responsibility in the Digital Age".into(),
            title_vi: "Viết bài luận (150–230 từ): Trách nhiệm Giới trẻ với An toàn Mạng".into(),
            cefr: "B2".into(),
            topic: "Digital Ethics & Privacy".into(),
            duration_minutes: 16,
            is_custom: false,
            content: json!({
                "promptEn": "Write a well-structured essay (150–230 words) discussing how high school students can protect personal privacy online and contribute to a respectful, safe digital community.",
                "promptVi": "Viết bài luận (150–230 từ) bàn về cách học sinh THPT tự bảo vệ dữ liệu cá nhân trực tuyến và góp phần xây dựng cộng đồng mạng văn minh, an toàn.",
                "wordBank": ["digital footprint", "verification", "misinformation", "privacy settings", "ethical responsibility", "furthermore", "empathy"],
                "starterTemplate": "As teenagers spend increasing hours learning and socializing online, safeguarding personal cybersecurity has become an essential civic skill. First and foremost, students must treat their digital footprint thoughtfully...",
                "minWords": 100,
                "maxWords": 290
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
        LessonRecord {
            id: "c3-roleplay-5".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "Global Citizenship Forum: Heritage & Innovation".into(),
            title_vi: "Diễn đàn Công dân Toàn cầu: Bảo tồn Di sản & Đổi mới".into(),
            cefr: "B2".into(),
            topic: "Culture & Global Issues".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "UNESCO Youth Forum Chair (Dr. Elena)",
                "voiceRole": "academic",
                "openingEn": "Welcome to the Global Youth Heritage Forum! How do you think modern digital tools can empower young Vietnamese citizens to preserve local traditions while staying globally connected?",
                "openingVi": "Chào mừng bạn đến Diễn đàn Di sản Thanh niên Toàn cầu! Bạn nghĩ công cụ số hiện đại có thể giúp giới trẻ Việt Nam bảo tồn truyền thống địa phương đồng thời kết nối toàn cầu như thế nào?",
                "goals": [
                    "Đưa ra một sáng kiến kết hợp công nghệ và bảo tồn di sản",
                    "Nêu ví dụ di sản Việt Nam cụ thể và tác động cộng đồng",
                    "Đề xuất hợp tác thanh niên quốc tế và lời cảm ơn"
                ],
                "starterHints": [
                    { "en": "Youth volunteers can build bilingual 3D virtual tours of ancient crafts and folk music.", "vi": "Tình nguyện viên trẻ có thể xây dựng tour 3D song ngữ về nghề thủ công cổ và dân ca." },
                    { "en": "Digital storytelling bridges local heritage with international empathy.", "vi": "Kể chuyện số kết nối di sản địa phương với sự thấu cảm quốc tế." }
                ]
            }),
        },
        LessonRecord {
            id: "c3-listen-5".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Clean Energy Transition & Circular Economy".into(),
            title_vi: "Chuyển dịch Năng lượng Sạch & Kinh tế Tuần hoàn".into(),
            cefr: "B2".into(),
            topic: "Circular Economy".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "Traditional manufacturing follows a linear 'take-make-dispose' path that rapidly exhausts finite minerals. By contrast, a circular economy designs modular electronics, refurbishes solar panels, and recycles lithium batteries before they reach landfills. Coupling clean wind grids with circular product design can slash industrial waste by forty percent over the next decade.",
                "translationVi": "Sản xuất truyền thống đi theo mô hình tuyến tính 'khai thác – chế tạo – thải bỏ', làm cạn kiệt nhanh chóng khoáng sản hữu hạn. Trái lại, kinh tế tuần hoàn thiết kế thiết bị điện tử dạng mô-đun, tân trang tấm pin mặt trời và tái chế pin lithium trước khi ra bãi rác. Kết hợp lưới điện gió sạch với thiết kế sản phẩm tuần hoàn có thể cắt giảm 40% rác thải công nghiệp trong thập kỷ tới.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What does the traditional linear economy model follow?",
                        "options": ["Refurbish and share", "Take-make-dispose", "Modular battery reuse", "Wind grid storage"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe mở đầu nói rõ: 'a linear take-make-dispose path'."
                    },
                    {
                        "type": "mcq",
                        "question": "By what percentage could clean grids and circular design cut industrial waste?",
                        "options": ["Ten percent", "Twenty-five percent", "Forty percent", "Ninety percent"],
                        "correctIndex": 2,
                        "explanationVi": "Câu cuối nêu số liệu: 'slash industrial waste by forty percent'."
                    }
                ],
                "fillBlank": {
                    "sentence": "A circular economy designs ______ electronics and recycles lithium batteries.",
                    "answer": "modular",
                    "hintVi": "Dạng mô-đun dễ tháo lắp thay thế"
                },
                "dictation": "Traditional manufacturing follows a linear path that rapidly exhausts finite minerals."
            }),
        },
        LessonRecord {
            id: "c3-listen-6".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Biotechnology & Preventive Digital Healthcare".into(),
            title_vi: "Công nghệ Sinh học & Y tế Số Phòng ngừa".into(),
            cefr: "B2".into(),
            topic: "Biotech & Health".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "Advances in genomic screening and wearable biosensors are shifting modern medicine from reactive treatment toward early preventive care. Instead of waiting for severe symptoms, doctors can analyze anonymized vital trends and customize nutrition or targeted therapies. Nevertheless, hospitals must strictly encrypt patient records to guarantee informed consent and equitable access across rural clinics.",
                "translationVi": "Những tiến bộ về sàng lọc hệ gen và cảm biến sinh học đeo tay đang chuyển dịch y học hiện đại từ điều trị thụ động sang chăm sóc phòng ngừa sớm. Thay vì chờ triệu chứng nặng, bác sĩ có thể phân tích xu hướng chỉ số sinh tồn ẩn danh để cá nhân hóa dinh dưỡng hoặc liệu pháp nhắm trúng đích. Tuy nhiên, bệnh viện phải mã hóa nghiêm ngặt hồ sơ bệnh nhân nhằm bảo đảm đồng thuận minh bạch và tiếp cận công bằng tới trạm y tế nông thôn.",
                "recommendedSpeed": 1.05,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "How are wearable biosensors shifting modern healthcare?",
                        "options": ["Toward reactive surgery only", "From reactive treatment toward early preventive care", "Away from nutrition science", "Eliminating rural clinics"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nêu: 'shifting modern medicine from reactive treatment toward early preventive care'."
                    },
                    {
                        "type": "mcq",
                        "question": "Why must hospitals strictly encrypt patient data?",
                        "options": ["To slow down appointments", "To ensure privacy, informed consent, and equitable trust", "To advertise wearables", "To delete medical records"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối nhấn mạnh yêu cầu mã hóa để đảm bảo quyền riêng tư/đồng thuận và tiếp cận công bằng."
                    }
                ],
                "fillBlank": {
                    "sentence": "Hospitals must strictly ______ patient records to guarantee informed consent.",
                    "answer": "encrypt",
                    "hintVi": "Mã hóa dữ liệu bảo mật"
                },
                "dictation": "Wearable biosensors shift modern medicine toward early preventive care."
            }),
        },
        LessonRecord {
            id: "c3-listen-7".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Equal Opportunities & Inclusive Leadership at Work".into(),
            title_vi: "Bình đẳng Cơ hội & Lãnh đạo Hòa nhập nơi Công sở".into(),
            cefr: "B2".into(),
            topic: "Gender Equality & Society".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "Research across global engineering firms consistently confirms that gender-diverse leadership teams outperform homogeneous boards in innovation and risk assessment. Expanding STEM scholarships for young women, offering transparent parental leave, and evaluating applicants purely by merit dismantle outdated workplace barriers. Inclusive workplaces thrive because every talented individual receives an equal chance to contribute.",
                "translationVi": "Nghiên cứu tại các tập đoàn kỹ thuật toàn cầu cho thấy đội ngũ lãnh đạo cân bằng giới vượt trội về đổi mới sáng tạo và đánh giá rủi ro so với hội đồng đơn nhất. Mở rộng học bổng STEM cho nữ sinh, áp dụng chế độ nghỉ thai sản minh bạch và đánh giá ứng viên thuần theo năng lực sẽ xóa bỏ rào cản lỗi thời. Môi trường làm việc hòa nhập phát triển mạnh khi mọi cá nhân tài năng đều có cơ hội cống hiến bình đẳng.",
                "recommendedSpeed": 1.05,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "In what areas do gender-diverse leadership teams outperform homogeneous boards?",
                        "options": ["Innovation and risk assessment", "Office rent spending", "Longer overtime hours", "Fewer scholarships"],
                        "correctIndex": 0,
                        "explanationVi": "Bài nghe nói rõ: 'outperform homogeneous boards in innovation and risk assessment'."
                    },
                    {
                        "type": "mcq",
                        "question": "Which policy helps remove outdated workplace barriers?",
                        "options": ["Hiding promotion criteria", "Evaluating applicants by merit and transparent parental leave", "Limiting STEM access", "Ignoring diversity metrics"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn văn nêu: 'evaluating applicants purely by merit' và 'transparent parental leave'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Evaluating applicants purely by ______ dismantles outdated workplace barriers.",
                    "answer": "merit",
                    "hintVi": "Thực lực / năng lực thực sự"
                },
                "dictation": "Gender-diverse leadership teams outperform homogeneous boards in innovation."
            }),
        },
        LessonRecord {
            id: "c3-speak-5".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Discussing Gender Equality & Fair Career Access".into(),
            title_vi: "Thảo luận Bình đẳng Giới & Cơ hội Nghề nghiệp Công bằng".into(),
            cefr: "B1 / B2".into(),
            topic: "Gender Equality".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Both boys and girls deserve equal encouragement to pursue robotics, medicine, or literature.",
                        "ipa": "/boʊθ bɔɪz ænd ɡɜːrlz dɪˈzɜːrv ˈiːkwəl ɪnˈkʌrɪdʒmənt tə pərˈsjuː roʊˈbɒtɪks/",
                        "meaningVi": "Cả nam và nữ sinh đều xứng đáng được khích lệ bình đẳng để theo đuổi rô-bốt, y khoa hay văn học.",
                        "focusTipVi": "Chú ý trọng âm 'en-COU-rage-ment' (âm 2) và 'pur-SUE' (/pərˈsjuː/)."
                    },
                    {
                        "text": "Transparent mentorship programs break stereotypes before university applications begin.",
                        "ipa": "/trænsˈpærənt ˈmentɔːrʃɪp ˈproʊɡræmz breɪk ˈsteriətaɪps bɪˈfɔːr ˌjuːnɪˈvɜːrsəti/",
                        "meaningVi": "Các chương trình cố vấn minh bạch phá bỏ định kiến trước khi học sinh nộp đơn đại học.",
                        "focusTipVi": "Phát âm chính xác 'stereotypes' (/ˈsteriətaɪps/) nhấn âm 1."
                    },
                    {
                        "text": "Fair parental leave allows fathers and mothers to share family responsibilities harmoniously.",
                        "ipa": "/feər pəˈrentəl liːv əˈlaʊz ˈfɑːðərz ænd ˈmʌðərz tə ʃeər rɪˌspɒnsəˈbɪlətiz/",
                        "meaningVi": "Chế độ nghỉ chăm con công bằng giúp cả cha và mẹ sẻ chia trách nhiệm gia đình hài hòa.",
                        "focusTipVi": "Nhấn vào 'parental', 'share', và đọc rõ âm tiết 're-spon-si-BI-li-ties'."
                    },
                    {
                        "text": "Merit-based recruitment strengthens both company productivity and social trust.",
                        "ipa": "/ˈmerɪt beɪst rɪˈkruːtmənt ˈstreŋθənz boʊθ ˈkʌmpəni ˌprɒdʌkˈtɪvəti ænd ˈsoʊʃəl trʌst/",
                        "meaningVi": "Tuyển dụng dựa trên thực lực củng cố cả năng suất doanh nghiệp lẫn niềm tin xã hội.",
                        "focusTipVi": "Bật rõ âm ghép cuối '-ngth-' trong 'strengthens'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-speak-6".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Cultural Identity in a Globalized World".into(),
            title_vi: "Giữ gìn Bản sắc Văn hóa trong Kỷ nguyên Toàn cầu hóa".into(),
            cefr: "B2".into(),
            topic: "Globalization & Culture".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Integrating globally does not require sacrificing our distinctive culinary and linguistic roots.",
                        "ipa": "/ˈɪntɪɡreɪtɪŋ ˈɡloʊbəli dʌz nɒt rɪˈkwaɪər ˈsækrɪfaɪsɪŋ ˈaʊər dɪˈstɪŋktɪv ˈkʌlɪneri ruːts/",
                        "meaningVi": "Hội nhập toàn cầu không đồng nghĩa phải hy sinh cội nguồn ẩm thực và ngôn ngữ đặc sắc của mình.",
                        "focusTipVi": "Đọc rõ 'dis-TINC-tive' (âm 2) và 'CU-li-nar-y' (âm 1)."
                    },
                    {
                        "text": "Young Vietnamese creators blend traditional Ao Dai motifs into contemporary sustainable fashion.",
                        "ipa": "/jʌŋ ˌviːetnəˈmiːz kriˈeɪtərz blend trəˈdɪʃənəl moʊˈtiːfs ˈɪntuː kənˈtemprəri ˈfæʃən/",
                        "meaningVi": "Các nhà sáng tạo trẻ Việt Nam hòa quyện họa tiết Áo dài truyền thống vào thời trang bền vững đương đại.",
                        "focusTipVi": "Phát âm 'motifs' (/moʊˈtiːfs/, nhấn âm 2) và 'con-TEM-po-rar-y'."
                    },
                    {
                        "text": "Cross-cultural dialogue fosters mutual respect rather than cultural assimilation.",
                        "ipa": "/ˌkrɒsˈkʌltʃərəl ˈdaɪəlɒɡ ˈfɒstərz ˈmjuːtʃuəl rɪˈspekt ˈrɑːðər ðæn əˌsɪməˈleɪʃən/",
                        "meaningVi": "Đối thoại liên văn hóa nuôi dưỡng sự tôn trọng lẫn nhau thay vì đồng hóa văn hóa.",
                        "focusTipVi": "Tạo ngắt nhịp nhẹ trước 'rather than' để làm nổi bật sự tương phản."
                    },
                    {
                        "text": "Fluency in English empowers us to share authentic Vietnamese stories worldwide.",
                        "ipa": "/ˈfluːənsi ɪn ˈɪŋɡlɪʃ ɪmˈpaʊərz ʌs tə ʃeər ɔːˈθentɪk ˌviːetnəˈmiːz ˈstɔːriz ˈwɜːrldwaɪd/",
                        "meaningVi": "Thông thạo tiếng Anh trao quyền để chúng ta kể những câu chuyện Việt Nam chân thực ra toàn cầu.",
                        "focusTipVi": "Nhấn giọng tự tin vào 'empowers' và 'authentic'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-5".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Circular Economy: Designing Out Waste From Day One".into(),
            title_vi: "Kinh tế Tuần hoàn: Loại bỏ Rác thải ngay từ Thiết kế".into(),
            cefr: "B2".into(),
            topic: "Circular Economy".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "For over a century, industrial prosperity relied on extracting raw materials, assembling short-lived goods, and discarding broken products into overflowing landfills. The circular economy reverses this wasteful premise by embedding repairability and material recovery into initial blueprints. Modular smartphones allow users to swap worn batteries in seconds, while textile startups convert discarded fishing nets into durable athletic jackets. Rather than merely slowing down disposal, circular systems keep valuable resources circulating cleanly at peak utility.",
                "translationVi": "Trong hơn một thế kỷ, sự thịnh vượng công nghiệp phụ thuộc vào việc khai thác nguyên liệu thô, lắp ráp hàng hóa vòng đời ngắn rồi thải bỏ sản phẩm hỏng ra các bãi rác quá tải. Kinh tế tuần hoàn đảo ngược tiền đề lãng phí này bằng cách lồng ghép khả năng sửa chữa và thu hồi vật liệu ngay từ bản thiết kế ban đầu. Điện thoại mô-đun cho phép người dùng tự thay pin cũ chỉ trong vài giây, còn các startup dệt may tái sinh lưới đánh cá bỏ đi thành áo khoác thể thao bền bỉ. Thay vì chỉ làm chậm việc vứt bỏ, hệ thống tuần hoàn giữ tài nguyên giá trị luân chuyển sạch sẽ ở hiệu suất tối đa.",
                "glossary": {
                    "prosperity": { "phonetic": "/prɒˈsperəti/", "partOfSpeech": "noun", "meaningVi": "sự thịnh vượng, phồn vinh", "explanationVi": "Tình trạng phát triển kinh tế và đời sống sung túc bền vững.", "exampleEn": "Clean innovation supports long-term prosperity.", "exampleVi": "Đổi mới xanh hỗ trợ sự thịnh vượng dài lâu." },
                    "repairability": { "phonetic": "/rɪˌperəˈbɪləti/", "partOfSpeech": "noun", "meaningVi": "khả năng dễ sửa chữa", "explanationVi": "Mức độ thuận tiện để mở, thay linh kiện và sửa thiết bị khi hỏng.", "exampleEn": "High repairability extends laptop lifespans.", "exampleVi": "Khả năng dễ sửa chữa kéo dài tuổi thọ laptop." },
                    "blueprint": { "phonetic": "/ˈbluːprɪnt/", "partOfSpeech": "noun", "meaningVi": "bản thiết kế chi tiết", "explanationVi": "Kế hoạch hoặc sơ đồ kỹ thuật ban đầu trước khi sản xuất.", "exampleEn": "Sustainability begins at the blueprint stage.", "exampleVi": "Tính bền vững bắt đầu từ khâu bản vẽ thiết kế." },
                    "discarded": { "phonetic": "/dɪˈskɑːrdɪd/", "partOfSpeech": "adjective", "meaningVi": "bị thải bỏ, bỏ đi", "explanationVi": "Vật dụng không còn dùng nữa và bị loại bỏ.", "exampleEn": "Recyclers turn discarded nets into yarn.", "exampleVi": "Đơn vị tái chế biến lưới bỏ đi thành sợi vải." },
                    "utility": { "phonetic": "/juːˈtɪləti/", "partOfSpeech": "noun", "meaningVi": "giá trị sử dụng, hữu ích", "explanationVi": "Công dụng và hiệu quả thực tế của tài nguyên hay sản phẩm.", "exampleEn": "Sharing tools maximizes everyday utility.", "exampleVi": "Chia sẻ dụng cụ tối ưu hóa giá trị sử dụng." }
                },
                "questions": [
                    {
                        "question": "How does a circular economy differ at the design stage?",
                        "options": ["It glues parts permanently", "It embeds repairability and material recovery into blueprints", "It shortens product warranties", "It expands landfill capacity"],
                        "correctIndex": 1,
                        "explanationVi": "Đoạn văn nêu: 'embedding repairability and material recovery into initial blueprints'."
                    },
                    {
                        "question": "What example of creative upcycling is mentioned in the passage?",
                        "options": ["Converting discarded fishing nets into athletic jackets", "Burning worn smartphone batteries", "Printing disposable paper phones", "Throwing textiles into rivers"],
                        "correctIndex": 0,
                        "explanationVi": "Câu văn viết: 'textile startups convert discarded fishing nets into durable athletic jackets'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-6".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Precision Medicine & Ethics of Digital Healthcare".into(),
            title_vi: "Y học Chính xác & Đạo đức trong Y tế Số".into(),
            cefr: "B2".into(),
            topic: "Biotechnology & Ethics".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "Modern biotechnology increasingly pairs artificial intelligence with genomic profiling to tailor treatments to each patient's unique biology—an approach called precision medicine. Telemedicine dashboards and smart inhalers now alert physicians before minor respiratory changes escalate into emergencies. Yet technological breakthroughs carry profound ethical responsibilities: algorithms trained exclusively on urban hospital datasets risk underperforming in remote regions unless diverse populations are fairly represented.",
                "translationVi": "Công nghệ sinh học hiện đại ngày càng kết hợp trí tuệ nhân tạo với giải mã hồ sơ gen để cá nhân hóa phác đồ phù hợp đặc điểm sinh học riêng của từng bệnh nhân—hướng tiếp cận gọi là y học chính xác. Bảng theo dõi khám từ xa và ống hít thông minh giúp cảnh báo bác sĩ trước khi thay đổi hô hấp nhỏ leo thang thành ca cấp cứu. Dẫu vậy, đột phá công nghệ luôn song hành trách nhiệm đạo đức sâu sắc: thuật toán chỉ huấn luyện trên dữ liệu bệnh viện đô thị có nguy cơ giảm chính xác ở vùng sâu vùng xa nếu dữ liệu đa dạng chưa được đại diện công bằng.",
                "glossary": {
                    "precision": { "phonetic": "/prɪˈsɪʒən/", "partOfSpeech": "noun", "meaningVi": "độ chính xác cao", "explanationVi": "Sự đúng đắn tỉ mỉ và phù hợp riêng cho từng trường hợp cụ thể.", "exampleEn": "Precision medicine avoids one-size-fits-all doses.", "exampleVi": "Y học chính xác tránh dùng liều thuốc rập khuôn." },
                    "escalate": { "phonetic": "/ˈeskəleɪt/", "partOfSpeech": "verb", "meaningVi": "leo thang, trở nên nghiêm trọng hơn", "explanationVi": "Chuyển biến nhanh từ mức nhẹ sang tình huống khẩn cấp hoặc lớn hơn.", "exampleEn": "Early alerts stop symptoms from escalating.", "exampleVi": "Cảnh báo sớm ngăn triệu chứng trở nặng." },
                    "breakthrough": { "phonetic": "/ˈbreɪkθruː/", "partOfSpeech": "noun", "meaningVi": "bước đột phá", "explanationVi": "Phát minh hoặc tiến bộ vượt bậc mở ra hướng giải quyết mới.", "exampleEn": "Diagnostic AI is a healthcare breakthrough.", "exampleVi": "AI chẩn đoán là một bước đột phá y tế." },
                    "exclusively": { "phonetic": "/ɪkˈskluːsɪvli/", "partOfSpeech": "adverb", "meaningVi": "chỉ riêng, độc quyền", "explanationVi": "Giới hạn duy nhất trong một nhóm hoặc phạm vi nhất định.", "exampleEn": "Models shouldn't train exclusively on one city.", "exampleVi": "Mô hình không nên chỉ học từ dữ liệu một thành phố." },
                    "represent": { "phonetic": "/ˌreprɪˈzent/", "partOfSpeech": "verb", "meaningVi": "đại diện, phản ánh đầy đủ", "explanationVi": "Có mặt tương xứng trong mẫu nghiên cứu hoặc tập dữ liệu.", "exampleEn": "Datasets must represent rural communities too.", "exampleVi": "Dữ liệu cần phản ánh cả cộng đồng nông thôn." }
                },
                "questions": [
                    {
                        "question": "What is the main goal of precision medicine?",
                        "options": ["Replacing doctors with robots", "Tailoring treatments to each patient's unique biology", "Giving every patient identical medication", "Removing telemedicine dashboards"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu định nghĩa rõ: 'tailor treatments to each patient's unique biology'."
                    },
                    {
                        "question": "Why might medical algorithms underperform in remote regions?",
                        "options": ["Rural clinics lack electricity forever", "They may be trained exclusively on urban hospital datasets", "Smart inhalers work only outdoors", "Doctors refuse digital tools"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối cảnh báo: 'algorithms trained exclusively on urban hospital datasets risk underperforming in remote regions'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-7".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Logic Cloze & Passage: ASEAN Clean Power Grids".into(),
            title_vi: "Đọc hiểu Logic: Mạng lưới Điện sạch ASEAN".into(),
            cefr: "B2".into(),
            topic: "Renewable Grids".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "Across Southeast Asia, sunshine peaks around midday while coastal wind speeds often surge after sunset. Connecting provincial solar farms and offshore wind turbines through smart cross-border grids allows neighboring nations to balance intermittent supply without firing backup coal plants. Because energy storage batteries remain capital-intensive, regional grid interconnection stands out as one of the fastest, most cost-effective pillars of decarbonization.",
                "translationVi": "Khắp Đông Nam Á, nắng thường đạt đỉnh vào giữa trưa trong khi tốc độ gió ven biển lại tăng mạnh sau hoàng hôn. Kết nối các trang trại điện mặt trời cấp tỉnh và tua-bin gió ngoài khơi thông qua lưới điện thông minh xuyên biên giới cho phép các quốc gia láng giềng cân bằng nguồn cung gián đoạn mà không cần đốt thêm nhà máy than dự phòng. Do pin lưu trữ quy mô lớn vẫn đòi hỏi vốn đầu tư cao, liên kết lưới điện khu vực nổi lên như một trong những trụ cột khử carbon nhanh và hiệu quả chi phí nhất.",
                "glossary": {
                    "surge": { "phonetic": "/sɜːrdʒ/", "partOfSpeech": "verb", "meaningVi": "tăng vọt, dâng mạnh", "explanationVi": "Tăng nhanh đột ngột về cường độ hoặc số lượng.", "exampleEn": "Wind power output surges in the evening.", "exampleVi": "Sản lượng điện gió tăng mạnh vào buổi tối." },
                    "intermittent": { "phonetic": "/ˌɪntərˈmɪtənt/", "partOfSpeech": "adjective", "meaningVi": "gián đoạn, không liên tục", "explanationVi": "Lúc có lúc không theo chu kỳ thời tiết như nắng và gió.", "exampleEn": "Smart grids stabilize intermittent solar energy.", "exampleVi": "Lưới thông minh ổn định nguồn năng lượng mặt trời gián đoạn." },
                    "capital-intensive": { "phonetic": "/ˈkæpɪtəl ɪnˈtensɪv/", "partOfSpeech": "adjective", "meaningVi": "đòi hỏi vốn đầu tư lớn", "explanationVi": "Cần lượng tài chính ban đầu rất cao để xây dựng hạ tầng.", "exampleEn": "Undersea power cables are capital-intensive.", "exampleVi": "Cáp điện ngầm dưới biển đòi hỏi vốn rất lớn." },
                    "pillar": { "phonetic": "/ˈpɪlər/", "partOfSpeech": "noun", "meaningVi": "trụ cột chính", "explanationVi": "Yếu tố nền tảng nâng đỡ toàn bộ chiến lược hoặc hệ thống.", "exampleEn": "Grid sharing is a pillar of clean energy.", "exampleVi": "Chia sẻ lưới điện là trụ cột của năng lượng sạch." },
                    "decarbonization": { "phonetic": "/ˌdiːˌkɑːrbənaɪˈzeɪʃən/", "partOfSpeech": "noun", "meaningVi": "quá trình khử carbon (giảm khí thải)", "explanationVi": "Chuyển đổi từ nhiên liệu hóa thạch sang năng lượng phát thải ròng bằng không.", "exampleEn": "ASEAN nations accelerate green decarbonization.", "exampleVi": "Các nước ASEAN đẩy nhanh quá trình khử carbon xanh." }
                },
                "questions": [
                    {
                        "question": "Why do solar farms and coastal wind turbines complement each other well?",
                        "options": ["Both stop producing power at noon", "Sunshine peaks at midday while coastal winds often surge after sunset", "Coal plants burn faster in daylight", "Solar panels generate wind automatically"],
                        "correctIndex": 1,
                        "explanationVi": "Câu đầu nêu rõ sự bù trừ thời gian: 'sunshine peaks around midday while coastal wind speeds often surge after sunset'."
                    },
                    {
                        "question": "Why is regional grid interconnection attractive right now?",
                        "options": ["Batteries are still capital-intensive, so sharing grids cuts fossil backups cheaply", "No transmission lines are needed", "Coal plants are faster to construct", "Electricity cannot travel across borders"],
                        "correctIndex": 0,
                        "explanationVi": "Câu cuối giải thích: 'Because energy storage batteries remain capital-intensive, regional grid interconnection stands out as one of the fastest, most cost-effective pillars'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-write-5".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Chart Description: Renewable Electricity Share (2015–2025)".into(),
            title_vi: "Mô tả Số liệu Biểu đồ (150–210 từ): Tỷ trọng Năng lượng Tái tạo".into(),
            cefr: "B2".into(),
            topic: "Academic Chart Writing".into(),
            duration_minutes: 16,
            is_custom: false,
            content: json!({
                "promptEn": "Write a concise academic summary (150–210 words) describing this trend data: Between 2015 and 2025, solar power share in a coastal province rose steadily from 6% to 28%, wind climbed from 4% to 19%, while coal declined from 65% to 35% (remaining electricity came from hydropower at ~18–25%). Summarize overall trends, highlight key shifts, and compare figures accurately.",
                "promptVi": "Viết đoạn mô tả biểu đồ chuẩn học thuật (150–210 từ) dựa trên số liệu giai đoạn 2015–2025: Điện mặt trời tăng từ 6% lên 28%, điện gió tăng từ 4% lên 19%, than đá giảm mạnh từ 65% xuống 35%, thủy điện giữ khoảng 18–25%.",
                "wordBank": ["overall", "witnessed a sharp rise", "steadily climbed", "declined significantly", "by contrast", "accounted for", "respectively", "over the decade"],
                "starterTemplate": "The data illustrates marked shifts in electricity generation across the coastal province between 2015 and 2025. Overall, clean solar and wind energy expanded substantially while dependence on coal fell noticeably...",
                "minWords": 100,
                "maxWords": 270
            }),
        },
        LessonRecord {
            id: "c3-write-6".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Preserving National Cultural Identity Amid Globalization".into(),
            title_vi: "Viết bài luận (160–240 từ): Bản sắc Văn hóa trong Toàn cầu hóa".into(),
            cefr: "B2".into(),
            topic: "Culture & Globalization".into(),
            duration_minutes: 16,
            is_custom: false,
            content: json!({
                "promptEn": "Write a well-reasoned essay (160–240 words) discussing how Vietnamese teenagers can embrace global opportunities while keeping local traditions, language, and heritage vibrant.",
                "promptVi": "Viết bài luận (160–240 từ) phân tích cách học sinh THPT Việt Nam vừa tự tin hội nhập quốc tế vừa gìn giữ ngôn ngữ, lễ hội và bản sắc văn hóa dân tộc sống động.",
                "wordBank": ["globalization", "cultural identity", "assimilation", "cherish", "contemporary", "bilingual", "harmoniously", "consequently"],
                "starterTemplate": "In an increasingly interconnected world, young Vietnamese learners encounter diverse global media every day. Far from weakening local identity, thoughtful global integration can actually revitalize traditional heritage...",
                "minWords": 110,
                "maxWords": 290
            }),
        },
        LessonRecord {
            id: "c3-roleplay-6".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "Summer Tech & Communications Internship Interview".into(),
            title_vi: "Phỏng vấn Thực tập sinh Mùa hè bằng Tiếng Anh".into(),
            cefr: "B2".into(),
            topic: "Career & Internships".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "Startup Hiring Lead (Mr. Kevin)",
                "voiceRole": "academic",
                "openingEn": "Good morning! Thanks for interviewing for our Youth Summer Internship. Could you walk me through a school project or club role where you solved a real problem under time pressure?",
                "openingVi": "Chào buổi sáng! Cảm ơn bạn đã tham gia phỏng vấn Thực tập Mùa hè. Bạn có thể kể lại một dự án trường học hoặc vai trò CLB nơi bạn giải quyết vấn đề thực tế dưới áp lực thời gian không?",
                "goals": [
                    "Trình bày kinh nghiệm dự án theo cấu trúc Tình huống – Hành động – Kết quả",
                    "Chứng minh khả năng phối hợp nhóm và kỹ năng tiếng Anh",
                    "Đặt câu hỏi thông minh về công việc thực tập và cảm ơn"
                ],
                "starterHints": [
                    { "en": "During our school STEM week, I rebuilt our presentation slides overnight after a file crash and led the demo cleanly.", "vi": "Trong tuần lễ STEM, em đã dựng lại slide trong đêm sau sự cố hỏng file và thuyết trình thành công." },
                    { "en": "I coordinated a 5-member bilingual media team to promote our Green Club campaign.", "vi": "Em từng điều phối nhóm truyền thông song ngữ 5 thành viên cho chiến dịch CLB Xanh." }
                ]
            }),
        },
        LessonRecord {
            id: "c3-roleplay-7".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "Mediating a High School Group Project Disagreement".into(),
            title_vi: "Điều phối & Giải quyết Bất đồng trong Nhóm Dự án".into(),
            cefr: "B2".into(),
            topic: "Leadership & Teamwork".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "Concerned Teammate (Jordan)",
                "voiceRole": "academic",
                "openingEn": "Honestly, I'm frustrated because half our team wants an ambitious live app demo on Friday, while others want safe slides only. Since you're coordinating us, how should we resolve this fairly?",
                "openingVi": "Thật lòng mình thấy hơi căng thẳng vì một nửa nhóm muốn demo app trực tiếp vào thứ Sáu, còn nửa kia chỉ muốn làm slide cho an toàn. Là nhóm trưởng, bạn định dung hòa chuyện này thế nào cho công bằng?",
                "goals": [
                    "Ghi nhận cảm xúc và lý do của cả hai phía một cách khách quan",
                    "Đề xuất giải pháp dung hòa khả thi kèm phương án dự phòng",
                    "Phân công rõ ràng, chốt lịch kiểm thử và giữ tinh thần đoàn kết"
                ],
                "starterHints": [
                    { "en": "I understand both sides: slides minimize technical risk, while a live demo showcases our effort.", "vi": "Mình hiểu cả hai phía: slide giảm rủi ro kỹ thuật, còn demo trực tiếp thể hiện nỗ lực nhóm." },
                    { "en": "What if we prepare clear slides plus a short recorded backup video of the working prototype?", "vi": "Hay là chúng ta chuẩn bị slide gọn kèm video quay sẵn bản chạy thử làm phương án dự phòng?" }
                ]
            }),
        },
        LessonRecord {
            id: "c3-listen-8".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Academic Lecture: Behavioral Nudges & Decision Psychology".into(),
            title_vi: "Bài giảng Học thuật: Cú hích Hành vi & Tâm lý Ra quyết định".into(),
            cefr: "B2".into(),
            topic: "Psychology & Economics".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "In behavioral economics, a 'nudge' refers to a subtle change in how choices are presented so people naturally make healthier or greener decisions without banning alternatives. For instance, placing fresh fruit salad at eye level in a school cafeteria increased student consumption by nearly thirty percent, even though fries remained available. Critics warn, however, that ethical nudges must stay transparent rather than manipulating unaware consumers.",
                "translationVi": "Trong kinh tế học hành vi, một 'cú hích' (nudge) là sự thay đổi tinh tế trong cách trình bày lựa chọn để mọi người tự nhiên chọn phương án lành mạnh hoặc xanh hơn mà không cần cấm đoán. Ví dụ, đặt salad trái cây tươi ngang tầm mắt ở căn tin trường giúp lượng tiêu thụ tăng gần 30% dù khoai tây chiên vẫn được bán. Tuy nhiên, giới phê bình lưu ý cú hích có đạo đức phải minh bạch thay vì thao túng người dùng.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "How does a behavioral nudge differ from a strict rule?",
                        "options": ["It fines rule-breakers heavily", "It gently reshapes choice architecture without banning options", "It eliminates cafeteria menus", "It uses secret discounts"],
                        "correctIndex": 1,
                        "explanationVi": "Bài giảng nêu: 'subtle change in how choices are presented... without banning alternatives'."
                    },
                    {
                        "type": "mcq",
                        "question": "What ethical safeguard do critics emphasize?",
                        "options": ["Higher fruit prices", "Transparency rather than hidden manipulation", "Removing desserts completely", "Automated student grading"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối nhấn mạnh: 'ethical nudges must stay transparent rather than manipulating unaware consumers'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Placing fruit at eye level increased student ______ by nearly thirty percent.",
                    "answer": "consumption",
                    "hintVi": "Sự tiêu thụ (danh từ học thuật)"
                },
                "dictation": "Ethical nudges must stay transparent rather than manipulating unaware consumers."
            }),
        },
        LessonRecord {
            id: "c3-speak-7".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Academic Discussion: Hedging & Diplomatic Disagreement".into(),
            title_vi: "Tranh biện Học thuật: Diễn đạt Rào đón & Phản biện Lịch sự".into(),
            cefr: "B2".into(),
            topic: "Academic Speaking".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "While that statistic appears compelling, we ought to examine regional differences first.",
                        "ipa": "/waɪl ðæt stəˈtɪstɪk əˈpɪərz kəmˈpelɪŋ wi ɔːt tuː ɪɡˈzæmɪn ˈriːdʒənəl ˈdɪfərənsɪz fɜːrst/",
                        "meaningVi": "Dù số liệu đó có vẻ thuyết phục, chúng ta nên xem xét sự khác biệt theo vùng trước đã.",
                        "focusTipVi": "Ngắt nhịp sau 'compelling' và dùng tông giọng điềm tĩnh, nhấn nhẹ ở 'examine regional differences'."
                    },
                    {
                        "text": "To a certain extent, standardized tests ensure fairness; nevertheless, portfolios capture creativity better.",
                        "ipa": "/tuː ə ˈsɜːrtən ɪkˈstent ˈstændərdaɪzd tests ɪnˈʃʊər ˈfeərnəs ˌnevərðəˈles pɔːrtˈfoʊlioʊz ˈkæptʃər ˌkriːeɪˈtɪvəti ˈbetər/",
                        "meaningVi": "Ở một mức độ nhất định, kỳ thi chuẩn hóa đảm bảo công bằng; tuy nhiên hồ sơ năng lực thể hiện sự sáng tạo tốt hơn.",
                        "focusTipVi": "Nhấn trọng âm chính xác ở 'stan-DAR-dized' (/ˈstændərdaɪzd/) và 'cre-a-TI-vi-ty'."
                    },
                    {
                        "text": "It is widely acknowledged that sustained reading expands both vocabulary depth and analytical stamina.",
                        "ipa": "/ɪt ɪz ˈwaɪdli əkˈnɒlɪdʒd ðæt səˈsteɪnd ˈriːdɪŋ ɪkˈspændz boʊθ vəˈkæbjələri depθ ænd ˌænəˈlɪtɪkəl ˈstæmɪnə/",
                        "meaningVi": "Ai cũng công nhận rằng việc đọc bền bỉ mở rộng cả chiều sâu từ vựng lẫn sức bền phân tích.",
                        "focusTipVi": "Đọc liền cụm rào đón 'It is widely acknowledged that...' thật trôi chảy."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-speak-8".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "IELTS Speaking Part 3: Urban Innovation & Youth Leadership".into(),
            title_vi: "Phản xạ Chuyên sâu: Đổi mới Đô thị & Vai trò Người trẻ".into(),
            cefr: "B2+".into(),
            topic: "Society & Leadership".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Young citizens bridge technology and civic empathy when designing accessible neighborhood spaces.",
                        "ipa": "/jʌŋ ˈsɪtɪzənz brɪdʒ tekˈnɒlədʒi ænd ˈsɪvɪk ˈempəθi wen dɪˈzaɪnɪŋ əkˈsesəbəl ˈneɪbərhʊd ˈspeɪsɪz/",
                        "meaningVi": "Công dân trẻ kết nối công nghệ và sự thấu cảm cộng đồng khi thiết kế không gian khu phố dễ tiếp cận.",
                        "focusTipVi": "Phân biệt âm /dʒ/ cuối 'bridge' và âm /s/ cuối 'spaces'."
                    },
                    {
                        "text": "Rather than treating climate transition as a sacrifice, forward-looking cities unlock green jobs.",
                        "ipa": "/ˈrɑːðər ðæn ˈtriːtɪŋ ˈklaɪmət trænˈzɪʃən æz ə ˈsækrɪfaɪs ˈfɔːrwərdˌlʊkɪŋ ˈsɪtiz ʌnˈlɒk ɡriːn dʒɒbz/",
                        "meaningVi": "Thay vì coi chuyển đổi khí hậu là sự hy sinh, các đô thị tầm nhìn mở ra nhiều việc làm xanh.",
                        "focusTipVi": "Đọc mượt âm /z/ hữu thanh ở 'cities' và 'jobs'."
                    },
                    {
                        "text": "Effective collaboration depends not merely on speaking eloquently, but on listening without bias.",
                        "ipa": "/ɪˈfektɪv kəˌlæbəˈreɪʃən dɪˈpendz nɒt ˈmɪərli ɒn ˈspiːkɪŋ ˈeləkwəntli bʌt ɒn ˈlɪsənɪŋ wɪˈðaʊt ˈbaɪəs/",
                        "meaningVi": "Hợp tác hiệu quả không chỉ dựa vào nói lưu loát mà còn ở việc lắng nghe không định kiến.",
                        "focusTipVi": "Cặp cấu trúc nhấn tương phản 'not merely..., but on...' đọc rõ trọng âm ở 'eloquently' và 'without bias'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-8".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Inference Reading: Slow Journalism in the Era of Instant Feeds".into(),
            title_vi: "Đọc hiểu Suy luận: Báo chí Chiều sâu trong Kỷ nguyên Tin tức Nhanh".into(),
            cefr: "B2+".into(),
            topic: "Media Literacy".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "Algorithmic news feeds reward immediacy, often elevating sensational headlines within seconds while leaving complex root causes unexamined. In response, a growing movement called 'slow journalism' intentionally steps back from the breaking-news race to verify multiple primary sources, consult domain scholars, and trace long-term social consequences. Advocates argue that although fewer articles are published weekly, readers gain durable mental models instead of fleeting outrage. Yet slow journalism faces an economic paradox: audiences expect free instant clicks even as investigative reporting demands weeks of patient fieldwork.",
                "translationVi": "Các bảng tin theo thuật toán thưởng cho tốc độ tức thời, thường đẩy các tiêu đề giật gân lên trong vài giây mà bỏ ngỏ nguyên nhân gốc rễ phức tạp. Đáp lại, phong trào 'báo chí chậm' cố ý lùi khỏi cuộc đua tin nóng để kiểm chứng nhiều nguồn gốc, tham vấn học giả chuyên ngành và lần theo hệ quả xã hội dài hạn. Người ủng hộ cho rằng dù số bài đăng hàng tuần ít hơn, độc giả thu được mô hình tư duy bền vững thay vì phẫn nộ thoáng qua. Tuy nhiên, báo chí chậm đối diện nghịch lý kinh tế: công chúng quen bấm tin miễn phí tức thì trong khi phóng sự điều tra đòi hỏi hàng tuần thực địa kiên nhẫn.",
                "glossary": {
                    "sensational": { "phonetic": "/senˈseɪʃənəl/", "partOfSpeech": "adjective", "meaningVi": "giật gân, câu view", "explanationVi": "Nhằm gây sốc hoặc kích thích tò mò hơn là phản ánh chính xác.", "exampleEn": "Avoid sharing sensational headlines before verifying.", "exampleVi": "Tránh chia sẻ tiêu đề giật gân trước khi kiểm chứng." },
                    "primary source": { "phonetic": "/ˈpraɪmeri sɔːrs/", "partOfSpeech": "noun", "meaningVi": "nguồn tư liệu gốc", "explanationVi": "Tài liệu, phỏng vấn trực tiếp hoặc số liệu gốc chưa qua diễn giải lại.", "exampleEn": "Good reporters always cross-check primary sources.", "exampleVi": "Phóng viên giỏi luôn đối chiếu nguồn tin gốc." },
                    "fleeting": { "phonetic": "/ˈfliːtɪŋ/", "partOfSpeech": "adjective", "meaningVi": "thoáng qua, chóng tàn", "explanationVi": "Kéo dài rất ngắn rồi nhanh chóng bị lãng quên.", "exampleEn": "Viral trends often spark only fleeting attention.", "exampleVi": "Xu hướng mạng thường chỉ tạo sự chú ý thoáng qua." },
                    "paradox": { "phonetic": "/ˈpærədɒks/", "partOfSpeech": "noun", "meaningVi": "nghịch lý", "explanationVi": "Hai thực tế tưởng như trái ngược nhau nhưng cùng tồn tại.", "exampleEn": "Free expectations create a funding paradox.", "exampleVi": "Kỳ vọng miễn phí tạo ra nghịch lý tài chính." },
                    "durable": { "phonetic": "/ˈdjʊərəbəl/", "partOfSpeech": "adjective", "meaningVi": "bền vững, lâu dài", "explanationVi": "Tồn tại vững chắc theo thời gian, không nhanh lỗi thời.", "exampleEn": "Deep reading builds durable understanding.", "exampleVi": "Đọc sâu xây dựng sự hiểu biết bền vững." }
                },
                "questions": [
                    {
                        "question": "What do advocates claim readers gain from slow journalism despite fewer articles?",
                        "options": ["Faster breaking alerts", "Durable mental models instead of fleeting outrage", "Simpler algorithmic feeds", "Shorter video clips"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc nêu: 'readers gain durable mental models instead of fleeting outrage'."
                    },
                    {
                        "question": "What economic paradox is described in the final sentence?",
                        "options": ["Scholars refuse interviews", "Readers expect free quick clicks while deep reporting needs costly fieldwork", "Print newspapers grow faster than phones", "Headlines are too short to monetize"],
                        "correctIndex": 1,
                        "explanationVi": "Câu cuối giải thích nghịch lý giữa kỳ vọng đọc miễn phí tức thì và chi phí thời gian thực địa dài."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-write-7".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Academic Paraphrasing & Argument Synthesis".into(),
            title_vi: "Luyện Viết: Diễn đạt lại (Paraphrasing) & Tổng hợp Lập luận B2".into(),
            cefr: "B2".into(),
            topic: "Academic Writing Skills".into(),
            duration_minutes: 12,
            is_custom: false,
            content: json!({
                "promptEn": "Write 110–160 words transforming this simple claim into an academic body paragraph using formal paraphrasing, hedging, and one concrete example: 'Schools should teach financial literacy early because many teens spend impulsively online.'",
                "promptVi": "Viết đoạn 110–160 từ nâng cấp nhận định sau thành đoạn thân bài học thuật (dùng paraphrasing, ngôn ngữ khách quan và 1 ví dụ cụ thể): 'Trường học nên dạy tài chính sớm vì nhiều bạn trẻ tiêu tiền bốc đồng online.'",
                "wordBank": ["financial literacy", "impulsive spending", "consequently", "equip", "budgeting", "long-term", "resilience", "evidence"],
                "starterTemplate": "Integrating practical financial literacy into secondary curricula can substantially curb impulsive digital spending among adolescents. Rather than merely restricting pocket money, structured budgeting workshops equip students with analytical habits to distinguish genuine needs from algorithmic marketing.",
                "minWords": 75,
                "maxWords": 195
            }),
        },
        LessonRecord {
            id: "c3-write-8".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Problem-Solution Essay: Youth Sleep & Academic Pressure".into(),
            title_vi: "Viết luận Problem-Solution: Thiếu ngủ & Áp lực Học đường".into(),
            cefr: "B2+".into(),
            topic: "Education & Wellbeing".into(),
            duration_minutes: 15,
            is_custom: false,
            content: json!({
                "promptEn": "Write a structured short essay (130–190 words) analyzing two main causes of chronic sleep deprivation among high school students and proposing practical remedies for both families and schools.",
                "promptVi": "Viết bài luận ngắn 130–190 từ phân tích 2 nguyên nhân chính khiến học sinh THPT thiếu ngủ kéo dài và đề xuất giải pháp khả thi cho gia đình lẫn nhà trường.",
                "wordBank": ["deprivation", "workload", "cognitive", "alleviate", "schedule", "well-being", "sustainable", "nevertheless"],
                "starterTemplate": "Chronic sleep deprivation has become a quiet obstacle to both academic performance and emotional resilience among high schoolers. While heavy evening test preparation and late-night screen exposure compound the problem, coordinated school scheduling and home digital curfews can meaningfully restore rest.",
                "minWords": 95,
                "maxWords": 220
            }),
        },
        LessonRecord {
            id: "c3-roleplay-8".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "International Youth Forum: Pitching an Education Innovation".into(),
            title_vi: "Diễn đàn Thanh niên Quốc tế: Thuyết trình Sáng kiến Giáo dục".into(),
            cefr: "B2+".into(),
            topic: "Global Forum & Innovation".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "Global Youth Forum Moderator (Dr. Elena)",
                "voiceRole": "academic",
                "openingEn": "Welcome to the Asia-Pacific Youth Education Forum! You have the floor to pitch one English-learning or digital-inclusion project for students in rural areas. What core problem does your initiative solve?",
                "openingVi": "Chào mừng bạn đến Diễn đàn Thanh niên Giáo dục Châu Á - Thái Bình Dương! Mời bạn trình bày ngắn gọn một sáng kiến hỗ trợ học tiếng Anh hoặc thu hẹp khoảng cách số cho học sinh vùng sâu vùng xa.",
                "goals": [
                    "Trình bày rõ vấn đề thực tế và đối tượng thụ hưởng của sáng kiến",
                    "Giải thích cách triển khai khả thi ngay cả khi mạng yếu hoặc chi phí thấp",
                    "Trả lời câu hỏi phản biện của điều phối viên về đo lường hiệu quả"
                ],
                "starterHints": [
                    { "en": "Thank you, Dr. Elena! Our initiative builds offline-first bilingual audio libraries so rural students can practice speaking without constant high-speed internet.", "vi": "Cảm ơn TS. Elena! Sáng kiến của em xây thư viện âm thanh song ngữ chạy offline trước để học sinh vùng xa luyện nói không phụ thuộc mạng mạnh." },
                    { "en": "We measure real progress every month through speaking benchmarks and vocabulary retention rates.", "vi": "Chúng em đo lường tiến bộ thực tế hàng tháng qua bài kiểm tra nói định kỳ và tỷ lệ nhớ từ vựng." }
                ]
            }),
        },
        LessonRecord {
            id: "c3-listen-9".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "Data Commentary: Renewable Grid & Storage Trends".into(),
            title_vi: "Nghe Phân tích Dữ liệu: Xu hướng Năng lượng Tái tạo & Pin Lưu trữ".into(),
            cefr: "B2".into(),
            topic: "Data & Energy".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "According to recent clean-grid data, utility-scale battery costs plunged by nearly forty percent over five years, dramatically improving how cities handle intermittent solar generation. In 2020, midday excess solar power frequently went unused; by 2025, smart storage hubs captured surplus megawatts and discharged clean electricity smoothly throughout peak evening demand between 6 PM and 9 PM.",
                "translationVi": "Theo số liệu lưới điện sạch gần đây, chi phí pin lưu trữ quy mô lớn đã giảm gần 40% trong năm năm, cải thiện mạnh mẽ cách các đô thị xử lý nguồn điện mặt trời gián đoạn. Năm 2020, điện mặt trời dư thừa buổi trưa thường bị bỏ phí; đến năm 2025, các trạm lưu trữ thông minh tích trữ lượng megawatt dư và xả điện sạch ổn định suốt khung giờ cao điểm tối từ 18h đến 21h.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "By roughly what percentage did utility-scale battery costs fall over five years?",
                        "options": ["Ten percent", "Nearly forty percent", "Five percent", "Over ninety percent"],
                        "correctIndex": 1,
                        "explanationVi": "Số liệu trong bài nghe nêu rõ chi phí giảm gần 40% ('nearly forty percent')."
                    },
                    {
                        "type": "mcq",
                        "question": "During which hours do smart storage hubs supply clean power to meet peak demand?",
                        "options": ["6 AM to 9 AM", "6 PM to 9 PM", "Midnight to 3 AM", "11 AM to 1 PM"],
                        "correctIndex": 1,
                        "explanationVi": "Bài nghe nhắc rõ khung giờ cao điểm tối: 'between 6 PM and 9 PM'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Smart storage hubs ______ clean electricity smoothly throughout peak evening demand.",
                    "answer": "discharged",
                    "hintVi": "Xả điện / phát điện ra (quá khứ)"
                },
                "dictation": "Smart storage hubs captured surplus megawatts cleanly."
            }),
        },
        LessonRecord {
            id: "c3-listen-10".into(),
            school_level: "cap3".into(),
            skill: "listening".into(),
            title: "University Seminar: Ethics of Generative AI & Attribution".into(),
            title_vi: "Hội thảo Đại học: Đạo đức AI Tạo sinh & Ghi nhận Tác quyền".into(),
            cefr: "B2+".into(),
            topic: "Technology Ethics".into(),
            duration_minutes: 9,
            is_custom: false,
            content: json!({
                "script": "During this afternoon's seminar, panelists agreed that generative tools expand creative access for students, yet transparent attribution remains essential. Whenever learners co-design illustrations or code prototypes with AI assistance, disclosing which prompts were guided by humans and citing original human datasets preserves trust across artistic and scientific communities.",
                "translationVi": "Trong buổi hội thảo chiều nay, các diễn giả thống nhất rằng công cụ AI tạo sinh mở rộng cơ hội sáng tạo cho sinh viên, nhưng ghi nhận nguồn minh bạch vẫn cực kỳ thiết yếu. Bất cứ khi nào người học đồng thiết kế minh họa hay nguyên mẫu phần mềm với sự hỗ trợ AI, việc nêu rõ phần gợi ý do con người dẫn dắt và trích dẫn bộ dữ liệu gốc của tác giả sẽ giữ vững niềm tin trong cộng đồng nghệ thuật và khoa học.",
                "recommendedSpeed": 1.0,
                "questions": [
                    {
                        "type": "mcq",
                        "question": "What safeguard did the seminar panelists agree remains essential alongside AI creativity?",
                        "options": ["Deleting all student drafts", "Transparent attribution and citing original sources", "Charging higher art fees", "Banning digital sketches"],
                        "correctIndex": 1,
                        "explanationVi": "Diễn giả nhấn mạnh 'transparent attribution' và 'citing original human datasets'."
                    },
                    {
                        "type": "mcq",
                        "question": "What positive effect of generative tools is mentioned first?",
                        "options": ["Expanding creative access for students", "Replacing university seminars", "Eliminating science labs", "Ending museum visits"],
                        "correctIndex": 0,
                        "explanationVi": "Mệnh đề đầu nói rõ: 'generative tools expand creative access for students'."
                    }
                ],
                "fillBlank": {
                    "sentence": "Transparent ______ preserves trust across artistic and scientific communities.",
                    "answer": "attribution",
                    "hintVi": "Sự ghi nhận nguồn gốc / tác quyền"
                },
                "dictation": "Transparent attribution preserves trust across scientific communities."
            }),
        },
        LessonRecord {
            id: "c3-speak-9".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Academic Collocations & Idioms in Context".into(),
            title_vi: "Luyện Nói B2+: Cụm từ Học thuật (Collocations) & Thành ngữ Chuẩn".into(),
            cefr: "B2".into(),
            topic: "Academic Vocabulary".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "Striking a delicate balance between screen innovation and face-to-face dialogue pays off.",
                        "ipa": "/ˈstraɪkɪŋ ə ˈdelɪkət ˈbæləns bɪˈtwiːn skriːn ˌɪnəˈveɪʃən ænd feɪs tuː feɪs ˈdaɪəlɒɡ peɪz ɒf/",
                        "meaningVi": "Giữ được sự cân bằng tinh tế giữa đổi mới công nghệ và đối thoại trực tiếp luôn mang lại trái ngọt.",
                        "focusTipVi": "Cụm từ đắt giá 'strike a delicate balance' và 'pay off' đọc trôi chảy liền mạch."
                    },
                    {
                        "text": "Empirical evidence sheds light on why peer mentoring dramatically curbs dropout rates.",
                        "ipa": "/ɪmˈpɪrɪkəl ˈevɪdəns ʃedz laɪt ɒn waɪ pɪər ˈmentɔːrɪŋ drəˈmætɪkli kɜːrbz ˈdrɒpaʊt reɪts/",
                        "meaningVi": "Bằng chứng thực nghiệm làm sáng tỏ lý do cố vấn đồng đẳng giảm mạnh tỷ lệ bỏ học.",
                        "focusTipVi": "Nhấn trọng âm 'em-PI-ri-cal' và bật rõ âm /z/ trong 'sheds, curbs'."
                    },
                    {
                        "text": "Addressing root causes rather than merely tackling symptoms yields lasting community impact.",
                        "ipa": "/əˈdresɪŋ ruːt ˈkɔːzɪz ˈrɑːðər ðæn ˈmɪərli ˈtæklɪŋ ˈsɪmptəmz jiːldz ˈlɑːstɪŋ kəˈmjuːnəti ˈɪmpækt/",
                        "meaningVi": "Giải quyết nguyên nhân gốc rễ thay vì chỉ xử lý triệu chứng bề nổi mang lại tác động bền vững.",
                        "focusTipVi": "Chú ý cặp collocation 'address root causes' và 'yield lasting impact'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-speak-10".into(),
            school_level: "cap3".into(),
            skill: "speaking".into(),
            title: "Oral Defense: Explaining Methodology & Limitations".into(),
            title_vi: "Bảo vệ Dự án Nghiên cứu: Phương pháp & Giới hạn Đề tài".into(),
            cefr: "B2+".into(),
            topic: "Research Presentation".into(),
            duration_minutes: 8,
            is_custom: false,
            content: json!({
                "sentences": [
                    {
                        "text": "We combined mixed-method surveys with acoustic recordings to evaluate high school pronunciation gains.",
                        "ipa": "/wi kəmˈbaɪnd mɪkst ˈmeθəd ˈsɜːrveɪz wɪð əˈkuːstɪk rɪˈkɔːrdɪŋz tuː ɪˈvæljueɪt haɪ skuːl prəˌnʌnsiˈeɪʃən ɡeɪnz/",
                        "meaningVi": "Nhóm em kết hợp khảo sát đa phương pháp với bản thu âm học thuật để đánh giá mức tiến bộ phát âm bậc THPT.",
                        "focusTipVi": "Đọc chính xác trọng âm từ 'me-tho-DO-logy / ME-thod', 'a-COUS-tic' và 'pro-nun-ci-A-tion'."
                    },
                    {
                        "text": "One acknowledged limitation is sample size; therefore, next semester we will expand to three provinces.",
                        "ipa": "/wʌn əkˈnɒlɪdʒd ˌlɪmɪˈteɪʃən ɪz ˈsæmpəl saɪz ˈðeərfɔːr nekst sɪˈmestər wi wɪl ɪkˈspænd tuː θriː ˈprɒvɪnsɪz/",
                        "meaningVi": "Một hạn chế được nhìn nhận là cỡ mẫu; vì vậy học kỳ tới chúng em sẽ mở rộng ra ba tỉnh.",
                        "focusTipVi": "Dừng nhẹ ở dấu chấm phẩy trước khi nhấn từ nối 'THERE-fore'."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-9".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Tech Ethics: Algorithmic Fairness & Human Oversight".into(),
            title_vi: "Đạo đức Công nghệ: Công bằng Thuật toán & Giám sát của Con người".into(),
            cefr: "B2+".into(),
            topic: "Tech Ethics".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "Automated screening systems promise rapid decisions across university admissions and healthcare triage, yet efficiency cannot justify opaque black-box rules. When training datasets mirror historical inequalities, algorithms inadvertently amplify subtle biases unless engineers conduct rigorous fairness audits. Consequently, leading ethics frameworks champion 'human-in-the-loop' governance: software surfaces structured insights, while accountable human reviewers retain final authority to override questionable edge cases and explain decisions respectfully.",
                "translationVi": "Hệ thống sàng lọc tự động hứa hẹn quyết định nhanh trong tuyển sinh đại học và phân loại y tế, nhưng hiệu suất không thể biện minh cho quy tắc hộp đen thiếu minh bạch. Khi bộ dữ liệu huấn luyện phản ánh bất bình đẳng lịch sử, thuật toán vô tình khuếch đại thiên kiến tinh vi nếu kỹ sư không kiểm định công bằng nghiêm ngặt. Vì vậy, các khung đạo đức tiên tiến đề cao quản trị 'có con người giám sát': phần mềm tổng hợp phân tích có cấu trúc, còn người đánh giá chịu trách nhiệm giữ quyền quyết định cuối cùng với các trường hợp ngoại lệ và giải thích minh bạch.",
                "glossary": {
                    "opaque": { "phonetic": "/oʊˈpeɪk/", "partOfSpeech": "adjective", "meaningVi": "mờ đục, thiếu minh bạch", "explanationVi": "Khó hiểu hoặc bị che khuất cơ chế bên trong (ngược với transparent).", "exampleEn": "Students distrust opaque grading algorithms.", "exampleVi": "Học sinh không tin tưởng các thuật toán chấm điểm thiếu minh bạch." },
                    "inadvertently": { "phonetic": "/ˌɪnədˈvɜːrtəntli/", "partOfSpeech": "adverb", "meaningVi": "vô tình, không chủ ý", "explanationVi": "Xảy ra ngoài ý muốn do thiếu kiểm tra kỹ.", "exampleEn": "Skewed samples can inadvertently introduce bias.", "exampleVi": "Mẫu dữ liệu lệch có thể vô tình gây ra thiên kiến." },
                    "rigorous": { "phonetic": "/ˈrɪɡərəs/", "partOfSpeech": "adjective", "meaningVi": "nghiêm ngặt, chặt chẽ", "explanationVi": "Được kiểm tra kỹ lưỡng theo chuẩn khoa học cao.", "exampleEn": "Every educational AI model needs rigorous testing.", "exampleVi": "Mọi mô hình AI giáo dục đều cần kiểm thử nghiêm ngặt." },
                    "accountable": { "phonetic": "/əˈkaʊntəbəl/", "partOfSpeech": "adjective", "meaningVi": "chịu trách nhiệm giải trình", "explanationVi": "Sẵn sàng giải thích và nhận trách nhiệm cho quyết định đưa ra.", "exampleEn": "Human reviewers remain accountable for final verdicts.", "exampleVi": "Người kiểm duyệt luôn chịu trách nhiệm cho kết luận cuối." }
                },
                "questions": [
                    {
                        "question": "Why might an algorithm amplify unfair biases even without programmer malice?",
                        "options": ["Hardware chips run too slowly", "Training datasets may mirror historical inequalities", "Users type in uppercase", "Screens display dark colors"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc giải thích khi bộ dữ liệu huấn luyện phản ánh bất bình đẳng quá khứ, thuật toán vô tình khuếch đại chúng."
                    },
                    {
                        "question": "What does 'human-in-the-loop' governance require?",
                        "options": ["Banning all structured insights", "Accountable human reviewers retaining final override authority", "Removing all audits", "Replacing educators with robots"],
                        "correctIndex": 1,
                        "explanationVi": "Người đánh giá chịu trách nhiệm giữ quyền xem xét và phủ quyết trường hợp ngoại lệ."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-read-10".into(),
            school_level: "cap3".into(),
            skill: "reading".into(),
            title: "Cross-Disciplinary Learning in a Rapidly Shifting Economy".into(),
            title_vi: "Tư duy Liên ngành & Học tập Suốt đời trong Nền Kinh tế Biến đổi Nhanh".into(),
            cefr: "B2+".into(),
            topic: "Lifelong Learning".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "passage": "For decades, higher education sorted teenagers neatly into narrow silos labeled 'purely technical' or 'purely humanities.' However, real breakthroughs—from accessible medical wearables to bilingual education software—rarely respect departmental walls. A software architect who understands cognitive psychology and cultural nuance designs tools learners genuinely embrace. Cultivating T-shaped mastery—combining deep expertise in one domain with empathetic curiosity across adjacent fields—equips high school graduates to thrive through unforeseen career shifts.",
                "translationVi": "Suốt nhiều thập kỷ, giáo dục từng phân chia thanh thiếu niên gọn vào những ngăn hẹp mang nhãn 'thuần kỹ thuật' hoặc 'thuần nhân văn'. Tuy nhiên, các bước đột phá thực sự — từ thiết bị y tế đeo tay dễ tiếp cận đến phần mềm giáo dục song ngữ — hiếm khi dừng lại ở ranh giới khoa ban. Một kiến trúc sư phần mềm am hiểu tâm lý học nhận thức và sắc thái văn hóa sẽ thiết kế nên công cụ được người học đón nhận thực lòng. Nuôi dưỡng năng lực chữ T — kết hợp chuyên môn sâu ở một lĩnh vực với sự tò mò thấu cảm ở các ngành lân cận — trang bị cho học sinh tốt nghiệp THPT bản lĩnh tỏa sáng qua mọi biến động nghề nghiệp.",
                "glossary": {
                    "silo": { "phonetic": "/ˈsaɪloʊ/", "partOfSpeech": "noun", "meaningVi": "ngăn tách biệt khép kín", "explanationVi": "Hệ thống hoặc nhóm chuyên môn hoạt động biệt lập, ít giao lưu chéo.", "exampleEn": "Modern research breaks down rigid academic silos.", "exampleVi": "Nghiên cứu hiện đại phá vỡ các ngăn học thuật khép kín." },
                    "nuance": { "phonetic": "/ˈnjuːɑːns/", "partOfSpeech": "noun", "meaningVi": "sắc thái tinh tế", "explanationVi": "Sự khác biệt nhỏ nhưng sâu sắc về ý nghĩa hoặc cảm xúc.", "exampleEn": "Good translators notice cultural nuance.", "exampleVi": "Biên dịch viên giỏi nhận ra sắc thái văn hóa tinh tế." },
                    "adjacent": { "phonetic": "/əˈdʒeɪsənt/", "partOfSpeech": "adjective", "meaningVi": "liền kề, lân cận", "explanationVi": "Nằm cạnh hoặc liên quan mật thiết tới lĩnh vực đang xét.", "exampleEn": "Explore adjacent fields like psychology and design.", "exampleVi": "Hãy khám phá các ngành lân cận như tâm lý học và thiết kế." },
                    "unforeseen": { "phonetic": "/ˌʌnfɔːrˈsiːn/", "partOfSpeech": "adjective", "meaningVi": "không lường trước được", "explanationVi": "Bất ngờ xảy ra ngoài dự đoán ban đầu.", "exampleEn": "Adaptability helps us navigate unforeseen changes.", "exampleVi": "Khả năng thích ứng giúp ta vượt qua biến động bất ngờ." }
                },
                "questions": [
                    {
                        "question": "What does 'T-shaped mastery' represent in the passage?",
                        "options": ["Studying only typing skills", "Deep expertise in one area paired with curiosity across adjacent fields", "Dropping technical majors completely", "Working alone without feedback"],
                        "correctIndex": 1,
                        "explanationVi": "Bài đọc định nghĩa: 'combining deep expertise in one domain with empathetic curiosity across adjacent fields'."
                    },
                    {
                        "question": "Why does cross-disciplinary thinking strengthen educational software?",
                        "options": ["It lowers electricity use", "Combining engineering with psychology and cultural nuance serves learners better", "It removes all graphics", "It shortens battery life"],
                        "correctIndex": 1,
                        "explanationVi": "Hiểu tâm lý nhận thức và sắc thái văn hóa giúp kiến trúc sư phần mềm thiết kế sản phẩm được người học yêu thích."
                    }
                ]
            }),
        },
        LessonRecord {
            id: "c3-write-9".into(),
            school_level: "cap3".into(),
            skill: "writing".into(),
            title: "Formal Letter: Recommending Green Campus Upgrades".into(),
            title_vi: "Viết Thư Đề xuất Trang trọng gửi Ban Giám hiệu (Formal Letter / Email)".into(),
            cefr: "B2".into(),
            topic: "Formal Correspondence".into(),
            duration_minutes: 12,
            is_custom: false,
            content: json!({
                "promptEn": "Write a concise formal email (120–170 words) to your School Principal proposing two cost-effective upgrades (water bottle refill stations and shaded reading benches). Maintain respectful tone, clear structure, and realistic benefits.",
                "promptVi": "Viết một bức thư điện tử trang trọng (120–170 từ) gửi Hiệu trưởng đề xuất 2 cải tiến tiết kiệm chi phí cho trường (trạm tiếp nước bình cá nhân & ghế đọc sách có bóng mát).",
                "wordBank": ["Principal", "propose", "cost-effective", "single-use", "well-being", "respectfully", "implement", "sincerely"],
                "starterTemplate": "Dear Principal Tran, I am writing on behalf of Class 11A to respectfully propose two practical improvements for our campus sustainability. Installing filtered water refill stations near the sports court could substantially reduce single-use plastic bottles while promoting student hydration.",
                "minWords": 80,
                "maxWords": 200
            }),
        },
        LessonRecord {
            id: "c3-roleplay-9".into(),
            school_level: "cap3".into(),
            skill: "roleplay".into(),
            title: "Tech Ethics Panel: AI Fairness & Student Privacy".into(),
            title_vi: "Tọa đàm Đạo đức Công nghệ: Công bằng AI & Quyền riêng tư Học sinh".into(),
            cefr: "B2+".into(),
            topic: "Tech Ethics Debate".into(),
            duration_minutes: 10,
            is_custom: false,
            content: json!({
                "persona": "Tech Ethics Panel Chair (Prof. Minh)",
                "voiceRole": "academic",
                "openingEn": "Thank you for joining our Student Tech Ethics Panel! Some districts want automated AI software to predict student exam scores from study logs alone. What ethical risk should we raise first?",
                "openingVi": "Cảm ơn bạn đã tham gia Tọa đàm Đạo đức Công nghệ Học sinh! Một số nơi muốn dùng AI tự động dự đoán điểm thi chỉ từ nhật ký học trực tuyến. Theo bạn, rủi ro đạo đức nào cần cảnh báo trước tiên?",
                "goals": [
                    "Chỉ ra rủi ro về thiên kiến dữ liệu (bias) hoặc thiếu minh bạch hộp đen",
                    "Đề xuất nguyên tắc bảo vệ quyền riêng tư hoặc cơ chế con người giám sát",
                    "Kết luận cân bằng giữa lợi ích hỗ trợ học tập và trách nhiệm giải trình"
                ],
                "starterHints": [
                    { "en": "Thank you, Professor! My primary concern is opaque black-box bias—study logs alone ignore offline effort and personal circumstances.", "vi": "Cảm ơn Giáo sư! Mối lo đầu tiên của em là thiên kiến hộp đen — nhật ký online bỏ qua nỗ lực học offline và hoàn cảnh riêng." },
                    { "en": "AI analytics should serve as early support alerts for caring teachers, with accountable human oversight rather than rigid automated verdicts.", "vi": "Phân tích AI chỉ nên đóng vai trò gợi ý hỗ trợ sớm cho thầy cô có tâm, luôn có con người giám sát thay vì phán quyết cứng nhắc." }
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
            "cap1",
            "reading",
            "It is raining outside today. What should Tom put on before walking to school?",
            "Hôm nay trời đang mưa bên ngoài. Tom nên mặc gì trước khi đi bộ tới trường?",
            ["Sunglasses", "A raincoat and boots", "Swimsuit", "Shorts only"],
            1,
            "Trời mưa cần mặc áo mưa ('raincoat') và đi ủng ('boots').",
        ),
        pq(
            "pt-5",
            5,
            "cap1",
            "vocabulary",
            "When the traffic light turns red, every car and motorbike must ______.",
            "Khi đèn giao thông chuyển đỏ, ô tô và xe máy phải làm gì?",
            ["fly", "stop", "sing", "swim"],
            1,
            "Đèn đỏ phải dừng lại ('stop').",
        ),
        pq(
            "pt-6",
            6,
            "cap2",
            "grammar",
            "While I ______ my homework last night, my friend called me.",
            "Chọn thì quá khứ phù hợp:",
            ["do", "did", "was doing", "have done"],
            2,
            "Hành động đang diễn ra trong quá khứ ('was doing') thì có hành động khác xen vào ('called').",
        ),
        pq(
            "pt-7",
            7,
            "cap2",
            "vocabulary",
            "To protect the environment, we should ______ plastic bottles instead of throwing them away.",
            "Chọn động từ phù hợp với ngữ cảnh bảo vệ môi trường:",
            ["recycle", "pollute", "waste", "destroy"],
            0,
            "'Recycle' nghĩa là tái chế.",
        ),
        pq(
            "pt-8",
            8,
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
            "pt-9",
            9,
            "cap2",
            "communication",
            "Excuse me, could you tell me how to ______ the History Museum?",
            "Cụm từ tự nhiên nhất để hỏi đường đến Bảo tàng Lịch sử:",
            ["get to", "arrive on", "walk into for", "listen at"],
            0,
            "'how to get to + địa điểm' là mẫu câu hỏi đường chuẩn và tự nhiên nhất.",
        ),
        pq(
            "pt-10",
            10,
            "cap2",
            "grammar",
            "If we plant more trees around school, the air ______ much fresher.",
            "Hoàn thành câu điều kiện loại 1:",
            ["became", "will be", "would had", "was"],
            1,
            "Câu điều kiện loại 1 (có thật ở hiện tại/tương lai): If + S + V(hiện tại), S + will + V.",
        ),
        pq(
            "pt-11",
            11,
            "cap3",
            "vocabulary",
            "Urban planners planted rooftop gardens to ______ the extreme summer heat.",
            "Chọn từ vựng học thuật phù hợp nhất:",
            ["exaggerate", "mitigate", "prohibit", "neglect"],
            1,
            "'Mitigate' nghĩa là giảm nhẹ tác động xấu (giảm nhiệt mùa hè).",
        ),
        pq(
            "pt-12",
            12,
            "cap3",
            "grammar",
            "Had we invested in renewable energy earlier, air pollution ______ significantly lower today.",
            "Đảo ngữ câu điều kiện hỗn hợp loại 3–2:",
            ["will be", "would have been", "would be", "is"],
            2,
            "Kết quả ở hiện tại ('today') nên mệnh đề chính dùng điều kiện loại 2: 'would be'.",
        ),
        pq(
            "pt-13",
            13,
            "cap3",
            "writing",
            "Which transition best introduces a contrasting academic argument?",
            "Từ nối nào phù hợp để mở đầu ý tương phản trong bài luận?",
            ["Furthermore,", "Consequently,", "Nevertheless,", "Similarly,"],
            2,
            "'Nevertheless,' (Tuy nhiên / Dẫu vậy) dùng để chuyển sang lập luận tương phản.",
        ),
        pq(
            "pt-14",
            14,
            "cap3",
            "reading",
            "While automation handles repetitive coding, human empathy remains indispensable. The word 'indispensable' is closest in meaning to:",
            "Từ 'indispensable' trong ngữ cảnh trên gần nghĩa nhất với từ nào?",
            ["optional", "irreplaceable", "outdated", "repetitive"],
            1,
            "'Indispensable' nghĩa là không thể thiếu / cực kỳ thiết yếu, gần nghĩa nhất với 'irreplaceable'.",
        ),
        pq(
            "pt-15",
            15,
            "cap3",
            "vocabulary",
            "Modular electronics boost ______, making it easy to swap worn batteries instead of discarding whole devices.",
            "Chọn danh từ học thuật phù hợp trong kinh tế tuần hoàn:",
            ["repairability", "congestion", "isolation", "assimilation"],
            0,
            "'Repairability' nghĩa là khả năng dễ sửa chữa và thay thế linh kiện.",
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
            v(profile_id, "raincoat", "/ˈreɪnkoʊt/", "áo mưa", "noun", "Put on your yellow raincoat!", "Hãy mặc áo mưa màu vàng vào nhé!", "cap1"),
            v(profile_id, "wooden", "/ˈwʊdən/", "bằng gỗ", "adjective", "My toys stay in a wooden box.", "Đồ chơi của mình nằm trong hộp gỗ.", "cap1"),
            v(profile_id, "colorful", "/ˈkʌlərfəl/", "sặc sỡ nhiều màu", "adjective", "I have ten colorful crayons.", "Mình có mười bút sáp nhiều màu.", "cap1"),
            v(profile_id, "breakfast", "/ˈbrekfəst/", "bữa sáng", "noun", "I eat healthy food for breakfast.", "Mình ăn đồ ăn lành mạnh cho bữa sáng.", "cap1"),
            v(profile_id, "lantern", "/ˈlæntərn/", "đèn lồng", "noun", "Red lanterns look pretty at Tet.", "Đèn lồng đỏ thật đẹp vào dịp Tết.", "cap1"),
            v(profile_id, "envelope", "/ˈenvəloʊp/", "phong bao", "noun", "Grandpa gives me a red envelope.", "Ông tặng mình một bao lì xì đỏ.", "cap1"),
            v(profile_id, "subject", "/ˈsʌbdʒɪkt/", "môn học", "noun", "English is my favorite subject.", "Tiếng Anh là môn học mình thích nhất.", "cap1"),
            v(profile_id, "balloon", "/bəˈluːn/", "quả bóng bay", "noun", "Pink balloons decorate the party.", "Bóng bay hồng trang trí bữa tiệc.", "cap1"),
            v(profile_id, "helmet", "/ˈhelmɪt/", "mũ bảo hiểm", "noun", "Wear a bright helmet on your bike.", "Hãy đội mũ bảo hiểm sáng màu khi đi xe đạp.", "cap1"),
            v(profile_id, "chore", "/tʃɔːr/", "việc nhà", "noun", "Watering flowers is a fun chore.", "Tưới hoa là một việc nhà thú vị.", "cap1"),
            v(profile_id, "neatly", "/ˈniːtli/", "gọn gàng, ngăn nắp", "adverb", "Fold your blanket neatly.", "Hãy gấp chăn thật gọn gàng nhé.", "cap1"),
            v(profile_id, "season", "/ˈsiːzən/", "mùa trong năm", "noun", "Spring is a colorful season.", "Mùa xuân là một mùa rực rỡ sắc màu.", "cap1"),
            v(profile_id, "mooncake", "/ˈmuːnkeɪk/", "bánh trung thu", "noun", "Grandma cuts sweet mooncakes.", "Bà cắt những chiếc bánh trung thu ngọt ngào.", "cap1"),
            v(profile_id, "dolphin", "/ˈdɒlfɪn/", "cá heo", "noun", "Dolphins leap above ocean waves.", "Cá heo nhảy lên khỏi những con sóng biển.", "cap1"),
            v(profile_id, "turtle", "/ˈtɜːrtəl/", "con rùa", "noun", "Sea turtles love clean water.", "Rùa biển thích làn nước sạch trong.", "cap1"),
            v(profile_id, "discover", "/dɪˈskʌvər/", "khám phá, phát hiện", "verb", "We discover a treasure map!", "Tụi mình phát hiện một tấm bản đồ kho báu!", "cap1"),
            v(profile_id, "compass", "/ˈkʌmpəs/", "chiếc la bàn", "noun", "Check the compass before walking.", "Xem la bàn trước khi đi bộ nhé.", "cap1"),
            v(profile_id, "reusable", "/ˌriːˈjuːzəbəl/", "dùng lại nhiều lần", "adjective", "Bring a reusable bottle to school.", "Mang bình nước dùng lại đến trường nhé.", "cap1"),
        ],
        "cap2" => vec![
            v(profile_id, "recycle", "/ˌriːˈsaɪkəl/", "tái chế", "verb", "We recycle paper at school.", "Chúng mình tái chế giấy ở trường.", "cap2"),
            v(profile_id, "opposite", "/ˈɒpəzɪt/", "đối diện", "preposition", "The library is opposite the park.", "Thư viện nằm đối diện công viên.", "cap2"),
            v(profile_id, "balance", "/ˈbæləns/", "cân bằng", "verb", "Balance study time and rest.", "Hãy cân bằng thời gian học và nghỉ.", "cap2"),
            v(profile_id, "notifications", "/ˌnoʊtɪfɪˈkeɪʃənz/", "thông báo", "noun", "Mute notifications while reading.", "Tắt thông báo khi đang đọc bài.", "cap2"),
            v(profile_id, "confident", "/ˈkɒnfɪdənt/", "tự tin", "adjective", "Practice makes you confident.", "Luyện tập giúp bạn tự tin hơn.", "cap2"),
            v(profile_id, "project", "/ˈprɒdʒekt/", "dự án", "noun", "Our science project won first prize.", "Dự án khoa học của nhóm mình đạt giải nhất.", "cap2"),
            v(profile_id, "festival", "/ˈfestɪvəl/", "lễ hội", "noun", "Hoi An lantern festival is magical.", "Lễ hội đèn lồng Hội An thật lung linh.", "cap2"),
            v(profile_id, "heritage", "/ˈherɪtɪdʒ/", "di sản", "noun", "We respect our national heritage.", "Chúng em trân trọng di sản dân tộc.", "cap2"),
            v(profile_id, "commute", "/kəˈmjuːt/", "đi lại hằng ngày", "verb", "Many students commute by bicycle.", "Nhiều học sinh đi học bằng xe đạp.", "cap2"),
            v(profile_id, "emissions", "/ɪˈmɪʃənz/", "khí phát thải", "noun", "Electric buses lower carbon emissions.", "Xe buýt điện giúp giảm khí thải carbon.", "cap2"),
            v(profile_id, "assemble", "/əˈsembəl/", "lắp ráp", "verb", "Our club loves to assemble robots.", "CLB tụi mình thích lắp ráp rô-bốt.", "cap2"),
            v(profile_id, "refreshed", "/rɪˈfreʃt/", "tỉnh táo, sảng khoái", "adjective", "Morning cycling leaves me refreshed.", "Đạp xe buổi sáng khiến mình rất sảng khoái.", "cap2"),
            v(profile_id, "wonder", "/ˈwʌndər/", "kỳ quan", "noun", "Ha Long Bay is a breathtaking wonder.", "Vịnh Hạ Long là kỳ quan ngoạn mục.", "cap2"),
            v(profile_id, "telescope", "/ˈtelɪskoʊp/", "kính thiên văn", "noun", "We watch Saturn through a telescope.", "Chúng mình ngắm Sao Thổ qua kính thiên văn.", "cap2"),
            v(profile_id, "bystander", "/ˈbaɪstændər/", "người chứng kiến", "noun", "Kind bystanders speak up safely.", "Người chứng kiến tử tế biết lên tiếng an toàn.", "cap2"),
            v(profile_id, "curiosity", "/ˌkjʊəriˈɒsəti/", "sự ham học hỏi", "noun", "Curiosity sparks scientific ideas.", "Trí tò mò khơi nguồn ý tưởng khoa học.", "cap2"),
            v(profile_id, "autonomous", "/ɔːˈtɒnəməs/", "tự hành, tự chủ", "adjective", "Mars rovers use autonomous driving.", "Xe Sao Hỏa dùng công nghệ tự hành.", "cap2"),
            v(profile_id, "counselor", "/ˈkaʊnsələr/", "cố vấn học đường", "noun", "A school counselor helps plan careers.", "Cố vấn trường giúp định hướng nghề nghiệp.", "cap2"),
            v(profile_id, "bandage", "/ˈbændɪdʒ/", "băng y tế", "noun", "Rinse the knee before using a bandage.", "Rửa sạch đầu gối trước khi dán băng y tế.", "cap2"),
            v(profile_id, "volunteer", "/ˌvɒlənˈtɪər/", "tình nguyện viên", "noun", "Volunteers sorted four hundred books.", "Các tình nguyện viên phân loại bốn trăm quyển sách.", "cap2"),
            v(profile_id, "turbidity", "/tɜːrˈbɪdəti/", "độ đục của nước", "noun", "Our filter lowered water turbidity.", "Bộ lọc của nhóm em đã giảm độ đục của nước.", "cap2"),
            v(profile_id, "lightweight", "/ˈlaɪtweɪt/", "gọn nhẹ", "adjective", "An e-reader is lightweight for trips.", "Máy đọc sách rất gọn nhẹ cho các chuyến đi.", "cap2"),
            v(profile_id, "sturdy", "/ˈstɜːrdi/", "chắc chắn, bền", "adjective", "Sturdy plastic jugs hold herbs well.", "Can nhựa chắc chắn giữ cây thảo mộc rất tốt.", "cap2"),
            v(profile_id, "spark", "/spɑːrk/", "khơi nguồn", "verb", "Curiosity sparks lively discussions.", "Sự tò mò khơi nguồn các thảo luận sôi nổi.", "cap2"),
        ],
        _ => vec![
            v(profile_id, "irreplaceable", "/ˌɪrɪˈpleɪsəbəl/", "không thể thay thế", "adjective", "Human empathy is irreplaceable.", "Sự thấu cảm của con người là không thể thay thế.", "cap3"),
            v(profile_id, "cultivate", "/ˈkʌltɪveɪt/", "trau dồi, nuôi dưỡng", "verb", "Cultivate lifelong learning habits.", "Hãy trau dồi thói quen học tập suốt đời.", "cap3"),
            v(profile_id, "mitigate", "/ˈmɪtɪɡeɪt/", "giảm nhẹ", "verb", "Trees mitigate urban heat.", "Cây xanh giúp giảm nhẹ nhiệt độ đô thị.", "cap3"),
            v(profile_id, "criteria", "/kraɪˈtɪriə/", "các tiêu chí", "noun", "Set clear criteria before deciding.", "Đặt tiêu chí rõ ràng trước khi quyết định.", "cap3"),
            v(profile_id, "sustainable", "/səˈsteɪnəbəl/", "bền vững", "adjective", "Seek sustainable solutions.", "Tìm kiếm các giải pháp bền vững.", "cap3"),
            v(profile_id, "perspective", "/pərˈspektɪv/", "góc nhìn, quan điểm", "noun", "From my perspective, reading matters.", "Theo góc nhìn của tôi, đọc sách rất quan trọng.", "cap3"),
            v(profile_id, "collaborate", "/kəˈlæbəreɪt/", "cộng tác", "verb", "Professionals will collaborate with AI tools.", "Chuyên gia sẽ cộng tác cùng công cụ AI.", "cap3"),
            v(profile_id, "indispensable", "/ˌɪndɪˈspensəbəl/", "không thể thiếu", "adjective", "Critical thinking remains indispensable.", "Tư duy phản biện vẫn không thể thiếu.", "cap3"),
            v(profile_id, "resilience", "/rɪˈzɪliəns/", "khả năng chống chịu", "noun", "Green infrastructure boosts flood resilience.", "Hạ tầng xanh nâng cao khả năng chống ngập.", "cap3"),
            v(profile_id, "digital footprint", "/ˈdɪdʒɪtəl ˈfʊtprɪnt/", "dấu chân số", "noun", "Protect your online digital footprint.", "Hãy bảo vệ dấu chân số trực tuyến của bạn.", "cap3"),
            v(profile_id, "intangible", "/ɪnˈtændʒəbəl/", "phi vật thể", "adjective", "Folk music is intangible heritage.", "Âm nhạc dân gian là di sản phi vật thể.", "cap3"),
            v(profile_id, "safeguard", "/ˈseɪfɡɑːrd/", "bảo vệ, gìn giữ", "verb", "Youth initiatives safeguard traditions.", "Sáng kiến thanh niên giúp gìn giữ truyền thống.", "cap3"),
            v(profile_id, "repairability", "/rɪˌperəˈbɪləti/", "khả năng dễ sửa chữa", "noun", "Modular devices improve repairability.", "Thiết bị mô-đun tăng khả năng dễ sửa chữa.", "cap3"),
            v(profile_id, "blueprint", "/ˈbluːprɪnt/", "bản thiết kế chi tiết", "noun", "Green blueprints eliminate early waste.", "Bản thiết kế xanh loại bỏ rác thải từ đầu.", "cap3"),
            v(profile_id, "breakthrough", "/ˈbreɪkθruː/", "bước đột phá", "noun", "Biosensors drive healthcare breakthroughs.", "Cảm biến sinh học tạo đột phá y tế.", "cap3"),
            v(profile_id, "intermittent", "/ˌɪntərˈmɪtənt/", "gián đoạn", "adjective", "Smart grids stabilize intermittent wind.", "Lưới thông minh ổn định nguồn gió gián đoạn.", "cap3"),
            v(profile_id, "assimilation", "/əˌsɪməˈleɪʃən/", "sự đồng hóa", "noun", "Dialogue prevents cultural assimilation.", "Đối thoại giúp tránh đồng hóa văn hóa.", "cap3"),
            v(profile_id, "merit", "/ˈmerɪt/", "thực lực, năng lực", "noun", "Fair hiring evaluates candidates by merit.", "Tuyển dụng công bằng đánh giá theo thực lực.", "cap3"),
            v(profile_id, "attribution", "/ˌætrɪˈbjuːʃən/", "sự ghi nhận nguồn", "noun", "Transparent attribution preserves scientific trust.", "Ghi nhận nguồn minh bạch giữ gìn niềm tin khoa học.", "cap3"),
            v(profile_id, "opaque", "/oʊˈpeɪk/", "mờ đục, thiếu minh bạch", "adjective", "Avoid opaque black-box scoring rules.", "Tránh các quy tắc chấm điểm hộp đen thiếu minh bạch.", "cap3"),
            v(profile_id, "rigorous", "/ˈrɪɡərəs/", "nghiêm ngặt, kỹ lưỡng", "adjective", "Fairness audits require rigorous testing.", "Kiểm định công bằng đòi hỏi kiểm thử nghiêm ngặt.", "cap3"),
            v(profile_id, "accountable", "/əˈkaʊntəbəl/", "chịu trách nhiệm giải trình", "adjective", "Human reviewers stay accountable for outcomes.", "Người kiểm duyệt luôn chịu trách nhiệm cho kết quả.", "cap3"),
            v(profile_id, "nuance", "/ˈnjuːɑːns/", "sắc thái tinh tế", "noun", "Designers should respect cultural nuance.", "Nhà thiết kế cần tôn trọng sắc thái văn hóa.", "cap3"),
            v(profile_id, "empirical", "/ɪmˈpɪrɪkəl/", "dựa trên thực nghiệm", "adjective", "Empirical evidence supports peer mentoring.", "Bằng chứng thực nghiệm ủng hộ cố vấn đồng đẳng.", "cap3"),
        ],
    }
}

#[allow(clippy::too_many_arguments)]
fn bq(
    id: &str,
    skill: &str,
    prompt_en: &str,
    prompt_vi: &str,
    audio_script: Option<&str>,
    passage: Option<&str>,
    options: [&str; 4],
    correct_index: usize,
    explanation_vi: &str,
) -> BenchmarkQuestion {
    BenchmarkQuestion {
        id: id.into(),
        skill: skill.into(),
        prompt_en: prompt_en.into(),
        prompt_vi: prompt_vi.into(),
        audio_script: audio_script.map(str::to_string),
        passage: passage.map(str::to_string),
        options: options.into_iter().map(str::to_string).collect(),
        correct_index,
        explanation_vi: explanation_vi.into(),
    }
}

pub fn default_benchmark_assessments() -> Vec<BenchmarkAssessment> {
    vec![
        BenchmarkAssessment {
            id: "bench-cap1".into(),
            school_level: "cap1".into(),
            title: "K-12 Explorer Check: Primary Starters → Movers".into(),
            title_vi: "Kiểm tra Năng lực Tổng hợp Cấp 1 (Chuẩn Cambridge Starters–Movers)".into(),
            cefr_target: "Pre-A1 → A1".into(),
            description_vi: "Gồm 10 câu đa kỹ năng: Nghe phát âm/hội thoại ngắn, Từ vựng chủ đề quen thuộc, Ngữ pháp cơ bản, Đọc hiểu & Sắp xếp câu.".into(),
            duration_minutes: 8,
            questions: vec![
                bq(
                    "b1-q1",
                    "listening",
                    "Listen carefully: Where does Lan put her red ruler?",
                    "Nghe audio và trả lời: Bạn Lan để chiếc thước kẻ màu đỏ ở đâu?",
                    Some("Hi! I'm Lan. I keep my red ruler inside my blue school bag, and my notebook stays on the desk."),
                    None,
                    ["On the bed", "Inside her blue school bag", "Under the chair", "In the kitchen"],
                    1,
                    "Lan nói rõ: 'I keep my red ruler inside my blue school bag'.",
                ),
                bq(
                    "b1-q2",
                    "listening",
                    "Listen and choose the correct weather & clothing advice:",
                    "Nghe audio: Hôm nay trời thế nào và bạn nhỏ cần mặc gì?",
                    Some("Look at the gray clouds today! It is windy and rainy, so please put on your yellow raincoat before going out."),
                    None,
                    ["Sunny — wear a cap", "Snowy — wear gloves", "Rainy — wear a yellow raincoat", "Hot — eat ice cream"],
                    2,
                    "Đoạn nghe nhắc đến mây xám, trời mưa gió và dặn mặc 'yellow raincoat'.",
                ),
                bq(
                    "b1-q3",
                    "vocabulary",
                    "Which word describes an animal with a very long neck at the zoo?",
                    "Từ nào chỉ bạn thú có chiếc cổ rất dài ở sở thú?",
                    None,
                    None,
                    ["Monkey", "Giraffe", "Rabbit", "Frog"],
                    1,
                    "'Giraffe' là hươu cao cổ — nổi bật với chiếc cổ rất dài.",
                ),
                bq(
                    "b1-q4",
                    "vocabulary",
                    "Dad helps wipe the table, and I water flowers on the ______. What is a fun home chore place?",
                    "Điền từ phù hợp: Bố lau bàn, còn mình tưới hoa ở ngoài ______.",
                    None,
                    None,
                    ["balcony", "helmet", "crayons", "envelope"],
                    0,
                    "'balcony' (ban công) là nơi đặt các chậu hoa cây cảnh.",
                ),
                bq(
                    "b1-q5",
                    "grammar",
                    "Choose the correct sentence:",
                    "Chọn câu đúng ngữ pháp nhất:",
                    None,
                    None,
                    [
                        "There are three playful monkey on the tree.",
                        "There is three playful monkeys on the tree.",
                        "There are three playful monkeys in the tree.",
                        "There am three playful monkeys on the tree.",
                    ],
                    2,
                    "Với số nhiều 'three monkeys' ta dùng 'There are' + danh từ thêm 's'.",
                ),
                bq(
                    "b1-q6",
                    "grammar",
                    "Every Sunday morning, my sister and I ______ badminton in the park.",
                    "Chia động từ đúng cho thói quen hàng tuần:",
                    None,
                    None,
                    ["plays", "play", "playing", "played"],
                    1,
                    "Chủ ngữ số nhiều 'my sister and I' (= we) ở hiện tại đơn đi với động từ nguyên mẫu 'play'.",
                ),
                bq(
                    "b1-q7",
                    "reading",
                    "Why did Pip the rabbit collect soft moss and dry twigs?",
                    "Đọc đoạn ngắn và trả lời: Chú thỏ Pip nhặt rêu mềm và cành khô để làm gì?",
                    None,
                    Some("Pip heard tiny chirps near the river. A baby bluebird had lost its nest. Pip hopped swiftly to fetch soft moss and dry twigs so Squirrel could help rebuild the bird's cozy home."),
                    ["To cook breakfast", "To rebuild the baby bluebird's nest", "To make a toy car", "To swim in the river"],
                    1,
                    "Đoạn văn viết Pip lấy rêu mềm và cành khô để dựng lại tổ ấm cho chú chim xanh non.",
                ),
                bq(
                    "b1-q8",
                    "writing",
                    "Which polite sentence best asks to borrow a friend's toy?",
                    "Câu viết nào lịch sự và đúng nhất để hỏi mượn đồ chơi của bạn?",
                    None,
                    None,
                    [
                        "Give me race car now!",
                        "May I play with your shiny race car, please?",
                        "I very like car your.",
                        "How many money is toy?",
                    ],
                    1,
                    "'May I ..., please?' là mẫu câu hỏi mượn cực kỳ lịch sự và chuẩn xác.",
                ),
                bq(
                    "b1-q9",
                    "reading",
                    "On Mid-Autumn night, why were children excited after Grandma cut mooncakes?",
                    "Đọc ngắn và trả lời: Sau khi bà cắt bánh trung thu, các bạn nhỏ reo hò đón tiết mục nào?",
                    None,
                    Some("Under the full moon, kids carried five-point star lanterns. Grandma cut sweet lotus-seed mooncakes while everyone cheered loudly for the joyful lion dance!"),
                    ["Snowball fight", "The joyful lion dance", "Rocket launch", "Football match"],
                    1,
                    "Các bạn nhỏ reo hò đón 'the joyful lion dance' (múa lân vui nhộn).",
                ),
                bq(
                    "b1-q10",
                    "vocabulary",
                    "Instead of single-use plastic bags, kids carry ______ cloth bags to protect sea turtles.",
                    "Chọn tính từ nghĩa 'có thể tái sử dụng nhiều lần' để bảo vệ rùa biển:",
                    None,
                    None,
                    ["reusable", "broken", "rusty", "heavy"],
                    0,
                    "'reusable cloth bags' nghĩa là túi vải dùng lại nhiều lần.",
                ),
            ],
        },
        BenchmarkAssessment {
            id: "bench-cap2".into(),
            school_level: "cap2".into(),
            title: "Junior Achiever Assessment: Cambridge KET → PET Ready".into(),
            title_vi: "Kiểm tra Năng lực Tổng hợp Cấp 2 (Định hướng A2–B1 THCS)".into(),
            cefr_target: "A2 → B1".into(),
            description_vi: "10 câu đánh giá cân bằng Nghe hiểu, Từ vựng đời sống/môi trường, Ngữ pháp (Thì, Điều kiện, Bị động), Đọc hiểu & Diễn đạt tự nhiên.".into(),
            duration_minutes: 10,
            questions: vec![
                bq(
                    "b2-q1",
                    "listening",
                    "Listen: What does the audio coach suggest students do with their phones during a 25-minute Pomodoro block?",
                    "Nghe audio và chọn lời khuyên đúng về thói quen học Pomodoro:",
                    Some("During a 25-minute Pomodoro study block, place your phone face down in another room so notifications cannot break your concentration."),
                    None,
                    [
                        "Keep gaming notifications on",
                        "Place the phone face down in another room",
                        "Check messages every five minutes",
                        "Watch short clips while reading",
                    ],
                    1,
                    "Cố vấn khuyên đặt điện thoại úp xuống ở phòng khác trong suốt 25 phút tập trung.",
                ),
                bq(
                    "b2-q2",
                    "listening",
                    "Listen: Why does the student switch from bus to cycling twice a week?",
                    "Nghe audio: Bạn học sinh đi xe đạp 2 buổi/tuần vì lợi ích gì?",
                    Some("I started cycling to school every Tuesday and Thursday morning. Not only does it cut carbon emissions, but it also leaves me refreshed before first period."),
                    None,
                    [
                        "Because buses are broken",
                        "To lower emissions and feel refreshed for class",
                        "To skip morning exercises",
                        "Because school moved farther",
                    ],
                    1,
                    "Bạn học sinh nêu 2 lợi ích: giảm phát thải ('cut carbon emissions') và tỉnh táo sảng khoái ('leaves me refreshed').",
                ),
                bq(
                    "b2-q3",
                    "vocabulary",
                    "Ha Long Bay is recognized globally as a breathtaking natural ______.",
                    "Chọn danh từ phù hợp nghĩa 'kỳ quan thiên nhiên':",
                    None,
                    None,
                    ["notification", "wonder", "commuter", "bystander"],
                    1,
                    "'natural wonder' nghĩa là kỳ quan thiên nhiên.",
                ),
                bq(
                    "b2-q4",
                    "vocabulary",
                    "Which adjective best fits fresh pho broth flavored with star anise and cinnamon?",
                    "Tính từ nào miêu tả mùi thơm ngào ngạt của gia vị phở?",
                    None,
                    None,
                    ["pickled", "aromatic", "crowded", "autonomous"],
                    1,
                    "'aromatic' nghĩa là có hương thơm thảo mộc/gia vị ngào ngạt.",
                ),
                bq(
                    "b2-q5",
                    "grammar",
                    "If more students ______ bicycles to school, city traffic noise would decrease noticeably.",
                    "Hoàn thành câu điều kiện loại 2:",
                    None,
                    None,
                    ["ride", "rode", "will ride", "are riding"],
                    1,
                    "Câu điều kiện loại 2 diễn tả giả định ở hiện tại: If + S + V2/ed ('rode'), S + would + V.",
                ),
                bq(
                    "b2-q6",
                    "grammar",
                    "My teammate finished the science poster early, ______ we still rehearsed our presentation twice.",
                    "Chọn liên từ tương phản nối hai mệnh đề:",
                    None,
                    None,
                    ["because", "yet", "unless", "so that"],
                    1,
                    "'yet' (= tuy nhiên / nhưng) nối hợp lý hai vế đối lập.",
                ),
                bq(
                    "b2-q7",
                    "reading",
                    "According to the mini-passage, how does Vietnamese banh mi blend two traditions?",
                    "Đọc đoạn ngắn và trả lời: Bánh mì Việt kết hợp hai truyền thống nào?",
                    None,
                    Some("Crispy baguettes filled with pickled carrots, fresh herbs, and grilled pork show how Vietnamese cooks creatively blend global baking techniques with local market freshness and affordability."),
                    [
                        "Fast shipping and frozen noodles",
                        "Global baking techniques with fresh local ingredients",
                        "Sweet desserts and hot soup",
                        "Museum recipes and spice imports",
                    ],
                    1,
                    "Đoạn văn viết: 'blend global baking techniques with local market freshness'.",
                ),
                bq(
                    "b2-q8",
                    "writing",
                    "Which sentence expresses polite preference most naturally in English?",
                    "Câu viết nào diễn đạt mong muốn tự nhiên, lịch sự nhất?",
                    None,
                    None,
                    [
                        "I very like join your Press Club.",
                        "I'd love to contribute photo stories to our school Press Club.",
                        "I want give me press pass soon.",
                        "Join club is good for me very much.",
                    ],
                    1,
                    "Cụm 'I'd love to contribute...' tự nhiên, lịch sự và đúng chuẩn A2–B1.",
                ),
                bq(
                    "b2-q9",
                    "listening",
                    "Listen: During a sudden nosebleed, what posture is safest?",
                    "Nghe hướng dẫn sơ cứu: Khi bị chảy máu cam nên ngồi tư thế nào?",
                    Some("For a sudden nosebleed, sit upright and lean slightly forward rather than tilting your head backward, then inform the school nurse."),
                    None,
                    [
                        "Tilt head far backward",
                        "Sit upright and lean slightly forward",
                        "Run fast around the yard",
                        "Lie flat without help",
                    ],
                    1,
                    "Hướng dẫn y tế học đường khuyên ngồi thẳng và hơi cúi về trước.",
                ),
                bq(
                    "b2-q10",
                    "vocabulary",
                    "Middle-school volunteers planted herbs in ______ plastic jugs that last for months.",
                    "Chọn tính từ mang nghĩa 'chắc chắn, bền bỉ':",
                    None,
                    None,
                    ["sturdy", "fragile", "silent", "pickled"],
                    0,
                    "'sturdy' nghĩa là cứng cáp, chắc chắn và bền lâu.",
                ),
            ],
        },
        BenchmarkAssessment {
            id: "bench-cap3".into(),
            school_level: "cap3".into(),
            title: "Senior Academic Mastery: THPT QG & IELTS Foundation (B1–B2+)".into(),
            title_vi: "Kiểm tra Năng lực Học thuật Cấp 3 (Chuẩn B1–B2+)".into(),
            cefr_target: "B1 → B2+".into(),
            description_vi: "10 câu đánh giá năng lực nghe bài giảng, từ vựng học thuật, ngữ pháp phức hợp, đọc suy luận & viết Paraphrasing.".into(),
            duration_minutes: 12,
            questions: vec![
                bq(
                    "b3-q1",
                    "listening",
                    "Listen: What happened when fresh fruit salad was placed at eye level in the cafeteria?",
                    "Nghe trích đoạn bài giảng: Đặt salad trái cây ngang tầm mắt mang lại kết quả gì?",
                    Some("Placing fresh fruit salad at eye level in a school cafeteria increased student consumption by nearly thirty percent, without banning any alternative items."),
                    None,
                    [
                        "Fruit sales dropped by half",
                        "Student fruit consumption rose by nearly 30%",
                        "Fries were completely banned",
                        "Lunch breaks became longer",
                    ],
                    1,
                    "Bài giảng nêu rõ lượng tiêu thụ tăng gần 30% mà không cần cấm lựa chọn khác.",
                ),
                bq(
                    "b3-q2",
                    "listening",
                    "Listen: Why do sustainable design researchers highlight modularity?",
                    "Nghe audio: Tại sao thiết kế mô-đun quan trọng trong kinh tế tuần hoàn?",
                    Some("When laptops are built with modular batteries and replaceable ports, users can extend device lifespan by years instead of generating toxic e-waste."),
                    None,
                    [
                        "It makes devices heavier",
                        "It helps extend lifespan and cut e-waste",
                        "It eliminates software updates",
                        "It doubles screen brightness",
                    ],
                    1,
                    "Linh kiện mô-đun giúp thay thế dễ dàng, kéo dài tuổi thọ thiết bị và giảm rác thải điện tử.",
                ),
                bq(
                    "b3-q3",
                    "vocabulary",
                    "Rather than chasing ______ online trends, deep reading builds durable analytical judgment.",
                    "Chọn tính từ học thuật trái nghĩa với 'durable' (bền vững):",
                    None,
                    None,
                    ["fleeting", "intangible", "resilient", "compelling"],
                    0,
                    "'fleeting' (thoáng qua, chóng tàn) đối lập trực tiếp với 'durable' (bền vững).",
                ),
                bq(
                    "b3-q4",
                    "vocabulary",
                    "To ______ urban heat islands, planners combine tree canopies with reflective roofs.",
                    "Chọn động từ mang nghĩa 'làm giảm nhẹ tác động':",
                    None,
                    None,
                    ["mitigate", "exaggerate", "discard", "assimilate"],
                    0,
                    "'mitigate' nghĩa là làm dịu bớt, giảm nhẹ mức độ nghiêm trọng của hiện tượng tiêu cực.",
                ),
                bq(
                    "b3-q5",
                    "grammar",
                    "Not only ______ lower carbon waste, but repairability policies also save students money.",
                    "Chọn cấu trúc đảo ngữ đúng sau 'Not only':",
                    None,
                    None,
                    [
                        "circular blueprints",
                        "do circular blueprints",
                        "circular blueprints do",
                        "doing circular blueprints",
                    ],
                    1,
                    "Khi 'Not only' đứng đầu câu, vế 1 đảo trợ động từ lên trước chủ ngữ: 'Not only do circular blueprints lower...'.",
                ),
                bq(
                    "b3-q6",
                    "grammar",
                    "______ intermittent solar output remains a technical challenge, smart grids increasingly balance demand.",
                    "Chọn liên từ nhượng bộ học thuật đúng:",
                    None,
                    None,
                    ["Despite", "Although", "Therefore", "Because of"],
                    1,
                    "Theo sau là một mệnh đề đầy đủ (S + V), nên dùng liên từ 'Although' thay vì giới từ 'Despite'.",
                ),
                bq(
                    "b3-q7",
                    "reading",
                    "What tension makes slow journalism economically challenging?",
                    "Đọc đoạn trích và suy luận nghịch lý của báo chí chiều sâu:",
                    None,
                    Some("Slow journalism steps back from instant headlines to verify primary sources and trace social impact. Yet it faces a funding paradox: audiences expect free immediate clicks even though investigative reporting demands weeks of patient fieldwork."),
                    [
                        "Primary sources never respond",
                        "Users expect free instant access despite high investigative costs",
                        "Articles are too short for ads",
                        "Print media banned digital links",
                    ],
                    1,
                    "Đoạn văn nêu rõ công chúng quen đọc miễn phí tức thì trong khi điều tra chuyên sâu tốn rất nhiều thời gian và chi phí.",
                ),
                bq(
                    "b3-q8",
                    "writing",
                    "Which academic paraphrase best upgrades: 'Schools should teach money skills because teens buy things too fast online'?",
                    "Chọn câu Paraphrase chuẩn văn phong học thuật B2+ nhất:",
                    None,
                    None,
                    [
                        "Schools must force kids not to touch online shops forever.",
                        "Integrating financial literacy into secondary curricula can substantially curb impulsive digital spending among adolescents.",
                        "Because teens are very fast buyers, money classes are nice things.",
                        "Online shops are bad, so students should never use cards.",
                    ],
                    1,
                    "Sử dụng cụm danh từ học thuật ('financial literacy', 'impulsive digital spending', 'adolescents') và động từ 'curb' chuẩn xác B2+.",
                ),
                bq(
                    "b3-q9",
                    "listening",
                    "Listen: How did smart storage hubs solve midday surplus solar energy by 2025?",
                    "Nghe số liệu năng lượng: Đến năm 2025, trạm lưu trữ thông minh giải quyết điện dư buổi trưa thế nào?",
                    Some("By 2025, smart storage hubs captured surplus midday megawatts and discharged clean electricity smoothly throughout peak evening demand between 6 PM and 9 PM."),
                    None,
                    [
                        "They shut down all solar panels",
                        "They captured surplus midday power and discharged it during 6–9 PM peaks",
                        "They doubled coal generation",
                        "They lowered hospital demand",
                    ],
                    1,
                    "Trạm pin lưu trữ tích điện dư ban trưa và phát đều đặn vào giờ cao điểm 18h–21h.",
                ),
                bq(
                    "b3-q10",
                    "reading",
                    "Why does 'human-in-the-loop' governance keep AI fair?",
                    "Đọc ngắn và suy luận vai trò quản trị 'có con người giám sát':",
                    None,
                    Some("Automated rules may amplify subtle training biases; therefore, accountable human reviewers retain authority to override questionable edge cases."),
                    [
                        "It skips all software testing",
                        "Accountable humans keep final override authority over questionable cases",
                        "It hides grading rules forever",
                        "It replaces teachers with scripts",
                    ],
                    1,
                    "Người đánh giá chịu trách nhiệm giữ quyền kiểm tra cuối và phủ quyết các ngoại lệ nhạy cảm.",
                ),
            ],
        },
    ]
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn curriculum_integrity_across_all_three_levels() {
        let lessons = default_lessons();
        let mut ids = HashSet::new();
        for l in &lessons {
            assert!(ids.insert(l.id.clone()), "Duplicate lesson id: {}", l.id);
            if l.skill == "reading" {
                let glossary = l.content["glossary"].as_object().expect("glossary object");
                assert!(!glossary.is_empty(), "Empty glossary for {}", l.id);
                let qs = l.content["questions"].as_array().expect("questions array");
                assert!(!qs.is_empty(), "Empty questions for {}", l.id);
            }
        }
        assert_eq!(lessons.len(), 144);
        assert_eq!(default_placement_questions().len(), 15);
        let benchmarks = default_benchmark_assessments();
        assert_eq!(benchmarks.len(), 3);
        for b in &benchmarks {
            assert_eq!(b.questions.len(), 10, "Expected 10 questions for {}", b.id);
        }
        for lv in ["cap1", "cap2", "cap3"] {
            assert_eq!(starter_vocab_for_level("p", lv).len(), 24);
            assert_eq!(
                lessons.iter().filter(|l| l.school_level == lv).count(),
                48,
                "Expected 48 lessons for {}",
                lv
            );
        }
    }
}

