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
            "cap2",
            "grammar",
            "While I ______ my homework last night, my friend called me.",
            "Chọn thì quá khứ phù hợp:",
            ["do", "did", "was doing", "have done"],
            2,
            "Hành động đang diễn ra trong quá khứ ('was doing') thì có hành động khác xen vào ('called').",
        ),
        pq(
            "pt-6",
            6,
            "cap2",
            "vocabulary",
            "To protect the environment, we should ______ plastic bottles instead of throwing them away.",
            "Chọn động từ phù hợp với ngữ cảnh bảo vệ môi trường:",
            ["recycle", "pollute", "waste", "destroy"],
            0,
            "'Recycle' nghĩa là tái chế.",
        ),
        pq(
            "pt-7",
            7,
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
            "pt-8",
            8,
            "cap2",
            "communication",
            "Excuse me, could you tell me how to ______ the History Museum?",
            "Cụm từ tự nhiên nhất để hỏi đường đến Bảo tàng Lịch sử:",
            ["get to", "arrive on", "walk into for", "listen at"],
            0,
            "'how to get to + địa điểm' là mẫu câu hỏi đường chuẩn và tự nhiên nhất.",
        ),
        pq(
            "pt-9",
            9,
            "cap3",
            "vocabulary",
            "Urban planners planted rooftop gardens to ______ the extreme summer heat.",
            "Chọn từ vựng học thuật phù hợp nhất:",
            ["exaggerate", "mitigate", "prohibit", "neglect"],
            1,
            "'Mitigate' nghĩa là giảm nhẹ tác động xấu (giảm nhiệt mùa hè).",
        ),
        pq(
            "pt-10",
            10,
            "cap3",
            "grammar",
            "Had we invested in renewable energy earlier, air pollution ______ significantly lower today.",
            "Đảo ngữ câu điều kiện hỗn hợp loại 3–2:",
            ["will be", "would have been", "would be", "is"],
            2,
            "Kết quả ở hiện tại ('today') nên mệnh đề chính dùng điều kiện loại 2: 'would be'.",
        ),
        pq(
            "pt-11",
            11,
            "cap3",
            "writing",
            "Which transition best introduces a contrasting academic argument?",
            "Từ nối nào phù hợp để mở đầu ý tương phản trong bài luận?",
            ["Furthermore,", "Consequently,", "Nevertheless,", "Similarly,"],
            2,
            "'Nevertheless,' (Tuy nhiên / Dẫu vậy) dùng để chuyển sang lập luận tương phản.",
        ),
        pq(
            "pt-12",
            12,
            "cap3",
            "reading",
            "While automation handles repetitive coding, human empathy remains indispensable. The word 'indispensable' is closest in meaning to:",
            "Từ 'indispensable' trong ngữ cảnh trên gần nghĩa nhất với từ nào?",
            ["optional", "irreplaceable", "outdated", "repetitive"],
            1,
            "'Indispensable' nghĩa là không thể thiếu / cực kỳ thiết yếu, gần nghĩa nhất với 'irreplaceable'.",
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
        assert_eq!(default_placement_questions().len(), 12);
        for lv in ["cap1", "cap2", "cap3"] {
            assert_eq!(starter_vocab_for_level("p", lv).len(), 12);
        }
    }
}

