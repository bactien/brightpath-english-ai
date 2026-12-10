use crate::models::{
    GuidedTutorStep, GuidedTutorTrack, GuidedTutorTurnInput, GuidedTutorTurnResponse,
    GuidedTutorWordScore,
};
use crate::phonetics::evaluate_pronunciation_offline;
use crate::safety::check_child_safety;
use serde_json::Value;

fn step(
    step_index: i32,
    phase: &str,
    title_vi: &str,
    teacher_prompt_en: &str,
    teacher_prompt_vi: &str,
    target_phrase_en: &str,
    target_ipa: &str,
    native_upgrade_en: &str,
    native_why_vi: &str,
    model_hint_en: &str,
) -> GuidedTutorStep {
    GuidedTutorStep {
        step_index,
        phase: phase.to_string(),
        title_vi: title_vi.to_string(),
        teacher_prompt_en: teacher_prompt_en.to_string(),
        teacher_prompt_vi: teacher_prompt_vi.to_string(),
        target_phrase_en: target_phrase_en.to_string(),
        target_ipa: target_ipa.to_string(),
        native_upgrade_en: native_upgrade_en.to_string(),
        native_why_vi: native_why_vi.to_string(),
        model_hint_en: model_hint_en.to_string(),
    }
}

fn track(
    id: &str,
    school_level: &str,
    title: &str,
    topic_vi: &str,
    focus_skill_vi: &str,
    cefr: &str,
    estimated_minutes: i32,
    steps: Vec<GuidedTutorStep>,
) -> GuidedTutorTrack {
    GuidedTutorTrack {
        id: id.to_string(),
        school_level: school_level.to_string(),
        title: title.to_string(),
        topic_vi: topic_vi.to_string(),
        focus_skill_vi: focus_skill_vi.to_string(),
        cefr: cefr.to_string(),
        estimated_minutes,
        steps,
    }
}

pub fn list_all_guided_tutor_tracks() -> Vec<GuidedTutorTrack> {
    vec![
        // ==================== CAP 1 (TIEU HOC: Pre-A1 - A1) ====================
        track(
            "gt-c1-1",
            "cap1",
            "Self-Intro & Favorite Things",
            "Giới thiệu bản thân & Sở thích",
            "Bật âm cuối /s/, /k/ và nối câu ngắn tự tin",
            "Pre-A1 – A1",
            6,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Hi there! Let's learn how to introduce yourself cheerfully. Listen to me first: My name is Minh and I love drawing. Now say it after me!",
                    "Chào con! Hôm nay cô trò mình tập giới thiệu bản thân thật tự tin nhé. Con nghe cô đọc mẫu rồi nói theo: My name is Minh and I love drawing.",
                    "My name is Minh and I love drawing",
                    "/maɪ neɪm ɪz mɪn ænd aɪ lʌv ˈdrɔːɪŋ/",
                    "Hey, I'm Minh, and I'm really into drawing!",
                    "Người bản xứ hay dùng 'I'm...' và 'I'm really into...' nghe thân thiện và tự nhiên hơn 'My name is / I love'.",
                    "My name is Anna and I love drawing.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng từ chuẩn",
                    "Great! Now repeat carefully, especially the /k/ and /s/ sounds at the end: I like cats and comic books.",
                    "Giỏi lắm! Giờ con đọc chậm rõ từng chữ, chú ý bật âm cuối /s/ ở 'cats' và 'books' nhé: I like cats and comic books.",
                    "I like cats and comic books",
                    "/aɪ laɪk kæts ænd ˈkɑːmɪk bʊks/",
                    "I'm a big fan of cats and comic books!",
                    "Cụm 'I'm a big fan of...' giúp bé nói sở thích tự nhiên như bạn nhỏ bản xứ.",
                    "I like cats and comic books.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Awesome! Now my question for you: What is your favorite color or animal, and why?",
                    "Tuyệt vời! Bây giờ cô hỏi thật nhé: Con thích con vật hoặc màu gì nhất? Con trả lời bằng câu tiếng Anh ngắn nha!",
                    "My favorite animal is the playful puppy",
                    "/maɪ ˈfeɪvərɪt ˈænɪməl ɪz ðə ˈpleɪfəl ˈpʌpi/",
                    "My absolute favorite is a playful puppy!",
                    "Thêm 'My absolute favorite...' tạo cảm xúc hào hứng tự nhiên.",
                    "My favorite animal is a dog because it is cute.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Let's put it all together like a native speaker! Say this whole friendly line: Hey, I'm Minh, and I'm a big fan of puppies!",
                    "Bước cuối cùng! Con ghép lại thật mượt như bạn nhỏ bản xứ nhé: Hey, I'm Minh, and I'm a big fan of puppies!",
                    "Hey I'm Minh and I'm a big fan of puppies",
                    "/heɪ aɪm mɪn ænd aɪm ə bɪɡ fæn əv ˈpʌpiz/",
                    "Hey! I'm Minh, and I'm a huge fan of puppies!",
                    "'huge fan of' nhấn mạnh niềm yêu thích rất tự nhiên trong giao tiếp hàng ngày.",
                    "Hey! I'm Minh, and I'm a huge fan of puppies!",
                ),
            ],
        ),
        track(
            "gt-c1-2",
            "cap1",
            "Ordering Juice & Snacks",
            "Gọi nước ép & đồ ăn nhẹ lịch sự",
            "Âm /θ/ (please/thank), cụm Can I have...?",
            "Pre-A1 – A1",
            6,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Welcome to Sunny Cafe! First, listen to how we ask politely: Can I have an orange juice, please?",
                    "Chào mừng con tới quán nước Mặt Trời! Con nghe mẫu câu xin đồ uống thật ngoan nhé: Can I have an orange juice, please?",
                    "Can I have an orange juice please",
                    "/kæn aɪ hæv ən ˈɔːrɪndʒ dʒuːs pliːz/",
                    "Could I get a glass of orange juice, please?",
                    "Ở quán nước, người bản xứ rất hay nói 'Could I get...' thay vì 'Can I have...'.",
                    "Can I have an orange juice, please?",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Nice voice! Now repeat this sentence clearly with the /s/ sound: Two small cookies and cold water, please.",
                    "Rất tốt! Giờ con luyện âm gió /s/ ở 'cookies': Two small cookies and cold water, please.",
                    "Two small cookies and cold water please",
                    "/tuː smɔːl ˈkʊkiz ænd koʊld ˈwɔːtər pliːz/",
                    "I'd love two small cookies with some cold water, please.",
                    "'I'd love...' nghe vừa lịch sự vừa ấm áp hơn cách liệt kê đơn thuần.",
                    "Two small cookies and cold water, please.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Here you go! Waiter asks: Would you like ice in your juice?",
                    "Nhân viên phục vụ hỏi con: 'Con có muốn thêm đá vào nước ép không?' Con trả lời bằng tiếng Anh nhé!",
                    "Yes just a little ice thank you",
                    "/jes dʒʌst ə ˈlɪtəl aɪs θæŋk juː/",
                    "Yes please, just a little bit of ice!",
                    "Nói 'just a little bit of ice' rất tự nhiên khi gọi đồ uống.",
                    "Yes, just a little ice, thank you.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Final step! Say the polite native order smoothly: Could I get an orange juice with light ice, please?",
                    "Con nói lại câu chuẩn bản xứ cực xịn này để hoàn thành buổi học nhé!",
                    "Could I get an orange juice with light ice please",
                    "/kʊd aɪ ɡet ən ˈɔːrɪndʒ dʒuːs wɪð laɪt aɪs pliːz/",
                    "Could I get an orange juice with light ice, please?",
                    "'light ice' là cụm bản xứ ngắn gọn thay cho 'less ice'.",
                    "Could I get an orange juice with light ice, please?",
                ),
            ],
        ),
        track(
            "gt-c1-3",
            "cap1",
            "Talking About Family & Pets",
            "Kể về Gia đình & Thú cưng",
            "Phân biệt số nhiều /z/ (brothers, sisters) và âm /ð/",
            "A1",
            6,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Let's talk about your family! Listen first: There are four people in my family.",
                    "Mình cùng kể về gia đình yêu thương nhé! Con nghe và nói theo cô: There are four people in my family.",
                    "There are four people in my family",
                    "/ðer ɑːr fɔːr ˈpiːpəl ɪn maɪ ˈfæməli/",
                    "We're a family of four!",
                    "'We're a family of four!' ngắn gọn, tự nhiên như người bản xứ hay kể chuyện.",
                    "There are four people in my family.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Listen carefully to the /ð/ sound in 'mother' and 'father': My mother cooks well and my father plays chess.",
                    "Chú ý đặt đầu lưỡi nhẹ với âm 'th' trong 'mother', 'father' và bật /s/ cuối 'cooks', 'plays' nhé!",
                    "My mother cooks well and my father plays chess",
                    "/maɪ ˈmʌðər kʊks wel ænd maɪ ˈfɑːðər pleɪz tʃes/",
                    "My mom's a great cook, and my dad loves playing chess.",
                    "Trong giao tiếp gia đình thân mật, 'mom' và 'dad' kết hợp 'a great cook' nghe rất đời thường.",
                    "My mother cooks well and my father plays chess.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "That sounds lovely! Tell me: What do you like doing with your family on Sunday?",
                    "Gia đình con thật ấm áp! Chủ nhật con thích làm gì cùng bố mẹ hoặc thú cưng nào?",
                    "We watch cartoons and walk our dog together",
                    "/wi wɑːtʃ kɑːrˈtuːnz ænd wɔːk ˈaʊər dɔːɡ təˈɡeðər/",
                    "We usually hang out together and walk our dog!",
                    "'hang out together' diễn tả việc quây quần bên nhau rất tự nhiên.",
                    "We watch movies and walk our dog together.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "You're doing awesome! Repeat this native-sounding sentence: We're a happy family of four and we love hanging out!",
                    "Chốt hạ bằng câu chuẩn bản xứ cực tự tin nhé con!",
                    "We're a happy family of four and we love hanging out",
                    "/wɪr ə ˈhæpi ˈfæməli əv fɔːr ænd wi lʌv ˈhæŋɪŋ aʊt/",
                    "We're a close-knit family of four, and we love hanging out!",
                    "'close-knit' nghĩa là gia đình gắn bó yêu thương nhau.",
                    "We're a happy family of four and we love hanging out.",
                ),
            ],
        ),
        track(
            "gt-c1-4",
            "cap1",
            "Asking Politely at School",
            "Xin phép & Nhờ bạn giúp ở lớp",
            "Ngữ điệu câu hỏi Yes/No đi lên ở cuối câu",
            "A1",
            5,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "At school, we ask friends or teachers nicely. Repeat after me: May I borrow your pencil, please?",
                    "Ở lớp học, con tập mượn đồ bạn thật lịch sự nhé. Nghe và nói theo cô: May I borrow your pencil, please?",
                    "May I borrow your pencil please",
                    "/meɪ aɪ ˈbɑːroʊ jʊr ˈpensəl pliːz/",
                    "Could I borrow your pencil for a second?",
                    "Thêm 'for a second' giúp lời nhờ vả nhẹ nhàng và thân thiện hơn.",
                    "May I borrow your pencil, please?",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Now practice asking the teacher clearly: Excuse me, could you say that again?",
                    "Khi chưa nghe rõ cô giáo giảng, con đọc câu này nhé (lên giọng nhẹ cuối câu):",
                    "Excuse me could you say that again",
                    "/ɪkˈskjuːz mi kʊd juː seɪ ðæt əˈɡen/",
                    "Excuse me, would you mind repeating that once more?",
                    "'would you mind repeating that' là cách hỏi cực kỳ lịch sự ở lớp học.",
                    "Excuse me, could you say that again?",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Sure, I can repeat! Now your friend drops a book. What can you say to help?",
                    "Bạn cùng bàn vừa làm rơi quyển sách, con nói câu gì để giúp bạn bằng tiếng Anh nào?",
                    "Let me help you pick up your book",
                    "/let mi help juː pɪk ʌp jʊr bʊk/",
                    "Here, let me grab that book for you!",
                    "'let me grab that for you' nghe nhanh nhẹn và gần gũi như bạn bè bản xứ.",
                    "Let me help you pick up your book.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Finish strong! Say this friendly line: Could I borrow your eraser for a second? Thanks a bunch!",
                    "Nói lại câu hoàn chỉnh kèm lời cảm ơn cực tự nhiên này nhé!",
                    "Could I borrow your eraser for a second thanks a bunch",
                    "/kʊd aɪ ˈbɑːroʊ jʊr ɪˈreɪsər fɔːr ə ˈsekənd θæŋks ə bʌntʃ/",
                    "Could I borrow your eraser for a sec? Thanks a bunch!",
                    "'for a sec' và 'Thanks a bunch!' được học sinh bản xứ dùng mỗi ngày.",
                    "Could I borrow your eraser for a second? Thanks a bunch!",
                ),
            ],
        ),
        track(
            "gt-c1-5",
            "cap1",
            "Describing My Weekend",
            "Kể về Ngày cuối tuần vui vẻ",
            "Phát âm đuôi -ed (/t/, /d/, /ɪd/) cơ bản",
            "A1",
            6,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Happy Monday! Let's tell our friends about the weekend. Repeat: On Saturday, I visited my grandparents.",
                    "Cùng kể chuyện cuối tuần nhé! Con chú ý đuôi '-ed' ở chữ 'visited' đọc là /ɪd/: On Saturday, I visited my grandparents.",
                    "On Saturday I visited my grandparents",
                    "/ɑːn ˈsætərdeɪ aɪ ˈvɪzɪtɪd maɪ ˈɡrænperənts/",
                    "Over the weekend, I went over to my grandparents' place!",
                    "'Over the weekend' và 'grandparents' place' nghe tự nhiên hơn cách kể sách giáo khoa.",
                    "On Saturday, I visited my grandparents.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Now practice the soft /t/ ending in 'watched' and /d/ in 'played': We played football and watched a funny movie.",
                    "Đọc rõ đuôi 'played' (/d/) và 'watched' (/t/) nhé con!",
                    "We played football and watched a funny movie",
                    "/wi pleɪd ˈfʊtbɔːl ænd wɑːtʃt ə ˈfʌni ˈmuːvi/",
                    "We kicked around a football and caught a funny movie.",
                    "'caught a movie' là cách người bản xứ hay nói thay cho 'watched a movie'.",
                    "We played football and watched a funny movie.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Fun! Now tell me about your Sunday: What did you eat or do that made you happy?",
                    "Vui quá! Còn Chủ nhật thì sao, con đã ăn món gì ngon hoặc chơi trò gì vui kể cô nghe nhé!",
                    "I ate mango ice cream and rode my bike",
                    "/aɪ eɪt ˈmæŋɡoʊ aɪs kriːm ænd roʊd maɪ baɪk/",
                    "I treated myself to mango ice cream and went for a bike ride!",
                    "'went for a bike ride' mượt mà hơn 'rode my bike' trong lời kể chuyện.",
                    "I ate ice cream and rode my bike in the park.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Awesome story! Wrap up with this native sentence: I had a blast over the weekend!",
                    "Con chốt buổi học bằng thành ngữ ngắn cực hay của người bản xứ: 'I had a blast' (tớ vui nổ trời luôn)!",
                    "I had a blast over the weekend",
                    "/aɪ hæd ə blæst ˈoʊvər ðə ˈwiːkend/",
                    "I had an absolute blast over the weekend!",
                    "'had a blast' là cụm bản xứ cực phổ biến khi khen cuối tuần tuyệt vời.",
                    "I had a blast over the weekend!",
                ),
            ],
        ),
        // ==================== CAP 2 (THCS: A2 - B1) ====================
        track(
            "gt-c2-1",
            "cap2",
            "Making Weekend Plans with Friends",
            "Rủ bạn & Thống nhất lịch cuối tuần",
            "Nối âm 'want to / going to', ngữ điệu rủ rê thân thiện",
            "A2 – B1",
            7,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Hey! Let's practice sounding natural when inviting a friend out. Repeat after me: Do you want to go to the bookstore this Saturday?",
                    "Khi rủ bạn đi chơi bằng tiếng Anh, ta không chỉ dịch từng chữ. Hãy đọc theo câu mẫu trước nhé:",
                    "Do you want to go to the bookstore this Saturday",
                    "/duː juː wɑːnt tuː ɡoʊ tuː ðə ˈbʊkstɔːr ðɪs ˈsætərdeɪ/",
                    "Are you up for checking out the bookstore this Saturday?",
                    "'Are you up for + V-ing' và 'checking out' nghe tự nhiên và thân thiện đúng chất teen bản xứ.",
                    "Do you want to go to the bookstore this Saturday?",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Nice! Watch your word stress in 'around' and 'afternoon': Let's meet around three in the afternoon near the gate.",
                    "Luyện nhấn đúng trọng âm ở 'around', 'afternoon' và bật âm cuối /t/ ở 'gate' nhé: Let's meet around three in the afternoon near the gate.",
                    "Let's meet around three in the afternoon near the gate",
                    "/lets miːt əˈraʊnd θriː ɪn ði ˌæftərˈnuːn nɪr ðə ɡeɪt/",
                    "How about we meet up around three by the main gate?",
                    "'meet up around three' tự nhiên hơn 'meet around three' trong giao tiếp bạn bè.",
                    "Let's meet around three in the afternoon near the gate.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Wait—three o'clock might be sunny! Suggest a backup plan or ask what your friend prefers.",
                    "Nếu 3 giờ chiều vẫn nắng gắt thì sao? Bạn hãy đề xuất đổi giờ hoặc gợi ý phương án khác nhé!",
                    "If it is too hot we can go at five instead",
                    "/ɪf ɪt ɪz tuː hɑːt wi kæn ɡoʊ æt faɪv ɪnˈsted/",
                    "If it's still scorching hot, we could push it to five instead.",
                    "'push it to five' (dời sang 5 giờ) và 'scorching hot' giúp câu nói có sắc thái bản xứ rõ rệt.",
                    "If it is too hot, we can go at five instead.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Great negotiation! Repeat the polished closing line: Sounds like a plan—let's touch base on Friday night!",
                    "Chốt lịch hẹn thật sành điệu bằng cụm bản xứ: 'Sounds like a plan' & 'touch base'!",
                    "Sounds like a plan let's touch base on Friday night",
                    "/saʊndz laɪk ə plæn lets tʌtʃ beɪs ɑːn ˈfraɪdeɪ naɪt/",
                    "Sounds like a solid plan—let's touch base Friday night!",
                    "'touch base' nghĩa là nhắn lại xác nhận với nhau, người bản xứ dùng cực nhiều.",
                    "Sounds like a plan—let's touch base on Friday night!",
                ),
            ],
        ),
        track(
            "gt-c2-2",
            "cap2",
            "Explaining Hobbies & School Clubs",
            "Chia sẻ Sở thích & Câu lạc bộ trường",
            "Trọng âm từ ghép & diễn đạt lý do thuyết phục",
            "A2 – B1",
            7,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Today we'll talk about clubs and hobbies without repeating 'I like' too much. Repeat: I joined the robotics club last semester.",
                    "Hôm nay ta luyện cách nói về CLB trường mà không bị lặp chữ 'I like'. Đọc theo câu mẫu nhé:",
                    "I joined the robotics club last semester",
                    "/aɪ dʒɔɪnd ðə roʊˈbɑːtɪks klʌb læst səˈmestər/",
                    "I signed up for the robotics club last term.",
                    "'signed up for' tự nhiên và năng động hơn 'joined' khi nói về đăng ký CLB.",
                    "I joined the robotics club last semester.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Focus on the /θ/ and /s/ clusters: It helps me think creatively and solve real problems.",
                    "Chú ý âm /θ/ của 'think' và cụm âm cuối '-s' trong 'problems':",
                    "It helps me think creatively and solve real problems",
                    "/ɪt helps mi θɪŋk kriˈeɪtɪvli ænd sɑːlv rɪəl ˈprɑːbləmz/",
                    "It pushes me to think outside the box and tackle real-world problems.",
                    "'think outside the box' và 'tackle problems' nâng hẳn đẳng cấp diễn đạt của bạn.",
                    "It helps me think creatively and solve real problems.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Awesome! Now explain to a classmate why they should try your favorite hobby too.",
                    "Bây giờ hãy thuyết phục một người bạn cùng thử sở thích hoặc CLB bạn yêu thích nhất nhé!",
                    "You should try it because it is relaxing and fun",
                    "/juː ʃʊd traɪ ɪt bɪˈkɔːz ɪt ɪz rɪˈlæksɪŋ ænd fʌn/",
                    "You ought to give it a shot—it's such a great way to unwind!",
                    "'give it a shot' (thử xem sao) và 'unwind' (thư giãn) rất tự nhiên ở trình độ B1.",
                    "You should try it because it helps you relax and make friends.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Now deliver your native upgrade smoothly: Honestly, it's been a great way to unwind and build confidence!",
                    "Nói lại câu chốt đầy tự tin này theo đúng ngữ điệu lên xuống nhé: Honestly, it's been a great way to unwind and build confidence!",
                    "Honestly it's been a great way to unwind and build confidence",
                    "/ˈɑːnɪstli ɪts bɪn ə ɡreɪt weɪ tuː ʌnˈwaɪnd ænd bɪld ˈkɑːnfɪdəns/",
                    "Honestly, it's been an amazing way to unwind and boost my confidence!",
                    "Mở đầu bằng 'Honestly,' và dùng 'boost my confidence' nghe trôi chảy như người bản xứ.",
                    "Honestly, it's been a great way to unwind and build confidence!",
                ),
            ],
        ),
        track(
            "gt-c2-3",
            "cap2",
            "Ordering & Customizing at a Cafe",
            "Gọi món & Yêu cầu riêng tại quán",
            "Lịch sự tự nhiên với 'less sugar / on the side / to go'",
            "A2 – B1",
            7,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Let's upgrade how we order food in English! Repeat: Could I have an iced milk tea with less sugar, please?",
                    "Đọc theo câu mẫu gọn rõ, lưu ý âm cuối /d/ ở 'iced' và 'could':",
                    "Could I have an iced milk tea with less sugar please",
                    "/kʊd aɪ hæv ən aɪst mɪlk tiː wɪð les ˈʃʊɡər pliːz/",
                    "Could I grab an iced milk tea with half sweetness, please?",
                    "'half sweetness' hoặc '50% sugar' là cách gọi đồ uống cực chuẩn bản xứ.",
                    "Could I have an iced milk tea with less sugar, please?",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Practice asking about ingredients clearly: Does this sandwich contain peanuts or spicy sauce?",
                    "Nhấn đúng trọng âm 'conTAIN', 'PEA-nuts', 'SPICY':",
                    "Does this sandwich contain peanuts or spicy sauce",
                    "/dʌz ðɪs ˈsænwɪtʃ kənˈteɪn ˈpiːnʌts ɔːr ˈspaɪsi sɔːs/",
                    "Just checking—does this sandwich have any peanuts or spicy sauce in it?",
                    "'Just checking...' mở đầu câu hỏi rất lịch sự và tự nhiên với nhân viên phục vụ.",
                    "Does this sandwich contain peanuts or spicy sauce?",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "No peanuts! Now tell the barista whether you want it for here or to take away, and ask for a receipt.",
                    "Quán xác nhận không có đậu phộng! Giờ bạn nói muốn mang đi (take away) và xin hóa đơn nhé:",
                    "I will take it to go and can I have a receipt",
                    "/aɪ wɪl teɪk ɪt tuː ɡoʊ ænd kæn aɪ hæv ə rɪˈsiːt/",
                    "I'll take it to go, please—and could I get a receipt as well?",
                    "Chú ý 'receipt' âm 'p' câm (/rɪˈsiːt/) và dùng 'I'll take it to go' cho mượt.",
                    "I will take it to go, and could I have a receipt?",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Final polish! Repeat smoothly: Could I grab that to go with the sauce on the side? Appreciate it!",
                    "Lặp lại câu gọi món chuyên nghiệp như khách bản xứ nhé!",
                    "Could I grab that to go with the sauce on the side appreciate it",
                    "/kʊd aɪ ɡræb ðæt tuː ɡoʊ wɪð ðə sɔːs ɑːn ðə saɪd əˈpriːʃieɪt ɪt/",
                    "Could I get that to go with the sauce on the side? Really appreciate it!",
                    "'on the side' (để riêng nước sốt) và 'Really appreciate it!' nghe rất văn minh.",
                    "Could I grab that to go with the sauce on the side? Appreciate it!",
                ),
            ],
        ),
        track(
            "gt-c2-4",
            "cap2",
            "Describing a Trip in Vietnam",
            "Giới thiệu Chuyến du lịch Việt Nam",
            "Thì Quá khứ đơn, tính từ miêu tả sinh động",
            "B1",
            8,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Imagine an international friend asks where you traveled! Repeat: Last summer, I traveled to Da Nang with my family.",
                    "Tập giới thiệu cảnh đẹp Việt Nam cho bạn nước ngoài nhé! Đọc mẫu trước:",
                    "Last summer I traveled to Da Nang with my family",
                    "/læst ˈsʌmər aɪ ˈtrævəld tuː dɑː næŋ wɪð maɪ ˈfæməli/",
                    "Last summer, my family and I took a trip down to Da Nang.",
                    "'took a trip down to...' nghe giàu hình ảnh hơn 'traveled to'.",
                    "Last summer, I traveled to Da Nang with my family.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Watch the consonant clusters in 'breathtaking' and 'street food': The beaches were breathtaking and the street food was unforgettable.",
                    "Luyện đọc tròn âm 'breathtaking' (/ˈbreθteɪkɪŋ/) và 'unforgettable':",
                    "The beaches were breathtaking and the street food was unforgettable",
                    "/ðə ˈbiːtʃɪz wɜːr ˈbreθteɪkɪŋ ænd ðə striːt fuːd wʌz ˌʌnfərˈɡetəbəl/",
                    "The coastline was absolutely breathtaking, and the local street food blew us away.",
                    "'blew us away' (làm tụi mình mê mẩn/ấn tượng mạnh) rất tự nhiên ở trình độ B1+.",
                    "The beaches were breathtaking and the street food was unforgettable.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Sounds amazing! What specific place or dish would you recommend most to a visitor?",
                    "Nếu bạn quốc tế chỉ có 1 ngày ở nơi đó, bạn sẽ gợi ý điểm tham quan hoặc món ăn nào nhất?",
                    "You should definitely visit Hoi An and try Cao Lau",
                    "/juː ʃʊd ˈdefɪnətli ˈvɪzɪt hɔɪ ɑːn ænd traɪ kaʊ laʊ/",
                    "If you ever go, you definitely shouldn't miss Hoi An's old town and a bowl of Cao Lau.",
                    "Cấu trúc 'you definitely shouldn't miss...' thuyết phục hơn 'you should visit'.",
                    "You should definitely visit Hoi An and try local noodles.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Nail the summary pitch: You definitely shouldn't miss the ancient town at sunset!",
                    "Nói lại câu chốt đầy cảm xúc này như hướng dẫn viên bản xứ nhé: You definitely shouldn't miss the ancient town at sunset!",
                    "You definitely shouldn't miss the ancient town at sunset",
                    "/juː ˈdefɪnətli ˈʃʊdənt mɪs ði ˈeɪnʃənt taʊn æt ˈsʌnset/",
                    "You really shouldn't miss the ancient town at sunset—it's unforgettable!",
                    "Nhấn giọng vào 'really shouldn't miss' và 'unforgettable' tạo sức hút cho lời khuyên.",
                    "You definitely shouldn't miss the ancient town at sunset!",
                ),
            ],
        ),
        track(
            "gt-c2-5",
            "cap2",
            "Handling a School Problem Politely",
            "Xin dời hạn / Giải quyết vấn đề ở lớp",
            "Cách xin lỗi trách nhiệm & đề xuất giải pháp",
            "B1",
            7,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Sometimes things go wrong with group homework. Repeat calmly: Sorry to bother you, Ms. Lan, could we talk for a minute?",
                    "Khi có sự cố bài tập nhóm, cách mở lời bình tĩnh rất quan trọng. Nghe và đọc theo:",
                    "Sorry to bother you could we talk for a minute",
                    "/ˈsɑːri tuː ˈbɑːðər juː kʊd wi tɔːk fɔːr ə ˈmɪnɪt/",
                    "Excuse me, Ms. Lan, do you have a quick moment to chat?",
                    "'do you have a quick moment' nhẹ nhàng hơn 'sorry to bother you' khi trao đổi công việc học tập.",
                    "Sorry to bother you, could we talk for a minute?",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Focus on past tense endings /d/ and /t/: Our team finished the slides, though one file failed to upload.",
                    "Chú ý phát âm rõ 'finished' (/t/) và 'failed' (/d/):",
                    "Our team finished the slides though one file failed to upload",
                    "/ˈaʊər tiːm ˈfɪnɪʃt ðə slaɪdz ðoʊ wʌn faɪl feɪld tuː ʌpˈloʊd/",
                    "We wrapped up all the slides, but we ran into a glitch uploading the final file.",
                    "'wrapped up' (hoàn tất) và 'ran into a glitch' (gặp trục trặc kỹ thuật) nghe rất chuyên nghiệp.",
                    "Our team finished the slides, though one file failed to upload.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "I understand technical issues happen! What solution can you propose right now?",
                    "Cô giáo lắng nghe rồi đó. Giờ bạn tự đề xuất giải pháp cụ thể (gửi qua email hoặc nộp trước 5h chiều) nhé:",
                    "I can send the file by email before five today",
                    "/aɪ kæn send ðə faɪl baɪ ˈiːmeɪl bɪˈfɔːr faɪv təˈdeɪ/",
                    "Could I email you the backup copy right after class so we stay on track?",
                    "'backup copy' và 'stay on track' thể hiện tinh thần chủ động chịu trách nhiệm.",
                    "I can email you the file right after class today.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Excellent maturity! Repeat the native takeaway: Thank you for understanding—we'll double check next time!",
                    "Kết thúc bằng câu cam kết chuyên nghiệp nhé: Thank you for understanding—we'll double check next time!",
                    "Thank you for understanding we'll double check next time",
                    "/θæŋk juː fɔːr ˌʌndərˈstændɪŋ wiːl ˈdʌbəl tʃek nekst taɪm/",
                    "Thanks so much for understanding—we'll definitely double-check it ahead of time next round!",
                    "'ahead of time' (trước thời hạn) giúp lời hứa thuyết phục hơn hẳn.",
                    "Thank you for understanding—we'll double-check next time!",
                ),
            ],
        ),
        // ==================== CAP 3 (THPT: B1 - B2+) ====================
        track(
            "gt-c3-1",
            "cap3",
            "Internship & Scholarship Self-Pitch",
            "Tự giới thiệu Phỏng vấn Thực tập / Học bổng",
            "Ngữ điệu tự tin, từ vựng học thuật & nghề nghiệp",
            "B1 – B2",
            8,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Welcome to interview coaching! First, deliver a crisp opening line: I'm a high school student passionate about technology and projects.",
                    "Tập phần mở đầu phỏng vấn ngắn gọn, súc tích mà vẫn nổi bật giá trị bản thân: I'm a high school student passionate about technology and projects.",
                    "I'm a high school student passionate about technology and projects",
                    "/aɪm ə haɪ skuːl ˈstuːdənt ˈpæʃənət əˈbaʊt tekˈnɑːlədʒi ænd ˈprɑːdʒekts/",
                    "I'm currently a high school junior with a strong passion for tech-driven community projects.",
                    "'with a strong passion for tech-driven...' cô đọng và chuyên nghiệp hơn trong môi trường phỏng vấn.",
                    "I'm a high school student passionate about technology and projects.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Articulate every syllable cleanly, especially 'delivered' and 'prototype': I led a team and delivered our prototype on schedule.",
                    "Nhấn rõ trọng âm 'prototype' và đuôi '-ed' ở 'delivered': I led a team and delivered our prototype on schedule.",
                    "I led a team and delivered our prototype on schedule",
                    "/aɪ led ə tiːm ænd dɪˈlɪvərd ˈaʊər ˈproʊtətaɪp ɑːn ˈskedʒuːl/",
                    "I spearheaded a four-member team and shipped our working prototype right on schedule.",
                    "Động từ 'spearheaded' (dẫn dắt tiên phong) và 'working prototype' tạo ấn tượng mạnh với nhà tuyển dụng.",
                    "I led a team and delivered our prototype on schedule.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Great concrete example! Now an interviewer asks: What is one strength you bring, and one area you're actively improving?",
                    "Nhà tuyển dụng hỏi: Điểm mạnh nhất của bạn là gì và bạn đang rèn thêm kỹ năng nào?",
                    "My strength is problem solving and I am improving time management",
                    "/maɪ streŋθ ɪz ˈprɑːbləm ˈsɑːlvɪŋ ænd aɪ æm ɪmˈpruːvɪŋ taɪm ˈmænɪdʒmənt/",
                    "My core strength lies in structured problem-solving, while I'm actively sharpening my time-blocking habits.",
                    "Dùng 'core strength lies in...' + hành động cụ thể ('time-blocking') thay cho cụm chung chung.",
                    "My strength is problem solving, and I'm working on prioritizing tasks.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Deliver this executive-ready closer: I'd love to contribute while learning rapidly from your mentors.",
                    "Chốt câu kết ấn tượng như ứng viên quốc tế B2+: I'd love to contribute while learning rapidly from your mentors.",
                    "I'd love to contribute while learning rapidly from your mentors",
                    "/aɪd lʌv tuː kənˈtrɪbjuːt waɪl ˈlɜːrnɪŋ ˈræpɪdli frʌm jʊr ˈmentɔːrz/",
                    "I'm excited to contribute from day one while learning quickly from experienced mentors.",
                    "'contribute from day one' thể hiện tinh thần sẵn sàng đóng góp ngay lập tức.",
                    "I'd love to contribute while learning rapidly from your mentors.",
                ),
            ],
        ),
        track(
            "gt-c3-2",
            "cap3",
            "Expressing & Defending an Opinion",
            "Nêu quan điểm & Lập luận học thuật",
            "Cấu trúc hedging lịch sự & từ nối lập luận",
            "B2",
            8,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "In academic speaking, avoid flat 'I think'. Repeat: From my perspective, AI works best when students verify facts.",
                    "Thay vì luôn dùng 'I think', hãy luyện cấu trúc mở quan điểm mạch lạc ở mức B2: From my perspective, AI works best when students verify facts.",
                    "From my perspective AI works best when students verify facts",
                    "/frʌm maɪ pərˈspektɪv eɪ aɪ wɜːrks best wen ˈstuːdənts ˈverɪfaɪ fækts/",
                    "From my standpoint, AI adds the most value when learners actively verify what it produces.",
                    "'adds the most value when...' diễn đạt tinh tế và học thuật hơn 'works best'.",
                    "From my perspective, AI works best when students verify facts.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Watch the stress in 'efficiency' and 'irreplaceable': While automation boosts efficiency, critical thinking remains irreplaceable.",
                    "Chú ý nhấn âm chính xác ở 'efficiency' và 'irreplaceable': While automation boosts efficiency, critical thinking remains irreplaceable.",
                    "While automation boosts efficiency critical thinking remains irreplaceable",
                    "/waɪl ˌɔːtəˈmeɪʃən buːsts ɪˈfɪʃənsi ˈkrɪtɪkəl ˈθɪŋkɪŋ rɪˈmeɪnz ˌɪrɪˈpleɪsəbəl/",
                    "Although automation clearly accelerates efficiency, independent judgment remains irreplaceable.",
                    "'accelerates efficiency' & 'independent judgment' là collocation tự nhiên trong văn phong tranh biện.",
                    "While automation boosts efficiency, critical thinking remains irreplaceable.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Fair point! Give one concrete classroom example to back up your stance.",
                    "Lập luận rất tốt! Hãy nêu 1 ví dụ cụ thể trong việc học để bảo vệ quan điểm đó nhé:",
                    "For example students can compare two sources before writing essays",
                    "/fɔːr ɪɡˈzæmpəl ˈstuːdənts kæn kəmˈper tuː ˈsɔːrsɪz bɪˈfɔːr ˈraɪtɪŋ ˈeseɪz/",
                    "To illustrate, students can cross-check two credible sources before drafting an essay.",
                    "'To illustrate' & 'cross-check two credible sources' nâng điểm Lexical Resource rõ rệt.",
                    "For instance, students can cross-check sources before writing an essay.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Now synthesize cleanly: Ultimately, technology should amplify human curiosity rather than replace it.",
                    "Hoàn thành bằng câu kết mang tầm học thuật chuẩn bản xứ:",
                    "Ultimately technology should amplify human curiosity rather than replace it",
                    "/ˈʌltɪmətli tekˈnɑːlədʒi ʃʊd ˈæmplɪfaɪ ˈhjuːmən ˌkjʊriˈɑːsəti ˈræðər ðæn rɪˈpleɪs ɪt/",
                    "Ultimately, technology ought to amplify human curiosity rather than substitute for it.",
                    "'Ultimately,... ought to amplify... rather than substitute for it' cho âm điệu bài nói thuyết phục.",
                    "Ultimately, technology should amplify human curiosity rather than replace it.",
                ),
            ],
        ),
        track(
            "gt-c3-3",
            "cap3",
            "Natural Small Talk & Networking",
            "Bắt chuyện tự nhiên trong môi trường quốc tế",
            "Câu hỏi mở tự nhiên, ngữ điệu thân mật chuyên nghiệp",
            "B1 – B2",
            7,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "At an international youth camp or conference, how do you break the ice naturally? Repeat: What brought you to today's workshop?",
                    "Luyện câu mở lời bắt chuyện lịch sự tại hội thảo/trại hè quốc tế:",
                    "What brought you to today's workshop",
                    "/wʌt brɔːt juː tuː təˈdeɪz ˈwɜːrkʃɑːp/",
                    "Hey there—what sparked your interest in today's workshop?",
                    "'what sparked your interest in...' tạo cảm giác tò mò chân thành hơn câu hỏi xã giao cứng nhắc.",
                    "What brought you to today's workshop?",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Practice smooth linking in 'been meaning to': I've been meaning to explore green energy topics lately.",
                    "Chú ý nối âm tự nhiên 'I've been meaning to' (/aɪv bɪn ˈmiːnɪŋ tuː/):",
                    "I've been meaning to explore green energy topics lately",
                    "/aɪv bɪn ˈmiːnɪŋ tuː ɪkˈsplɔːr ɡriːn ˈenərdʒi ˈtɑːpɪks ˈleɪtli/",
                    "I've actually been meaning to dive deeper into clean energy lately.",
                    "'dive deeper into' kết hợp 'actually been meaning to' nghe rất bản xứ.",
                    "I've been meaning to explore green energy topics lately.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Me too! Now keep the conversation flowing by asking a follow-up question and sharing briefly.",
                    "Đáp lại hào hứng rồi hỏi nối tiếp một câu để giữ mạch trò chuyện tự nhiên nhé!",
                    "That is cool how long have you worked on it",
                    "/ðæt ɪz kuːl haʊ lɔːŋ hæv juː wɜːrkt ɑːn ɪt/",
                    "Oh, no way! How long have you been involved in that space?",
                    "'involved in that space' chuyên nghiệp hơn 'worked on it' khi nói về lĩnh vực quan tâm.",
                    "That's awesome—how long have you been working on that?",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Wrap up smoothly before moving on: It was great chatting—let's definitely stay in touch!",
                    "Học cách kết thúc cuộc trò chuyện lịch thiệp và chuyên nghiệp:",
                    "It was great chatting let's definitely stay in touch",
                    "/ɪt wʌz ɡreɪt ˈtʃætɪŋ lets ˈdefɪnətli steɪ ɪn tʌtʃ/",
                    "It was genuinely great catching up—let's definitely stay in touch!",
                    "'genuinely great' nhấn mạnh sự chân thành trước khi chào tạm biệt.",
                    "It was great chatting—let's definitely stay in touch!",
                ),
            ],
        ),
        track(
            "gt-c3-4",
            "cap3",
            "Explaining a Complex Idea Simply",
            "Diễn giải ý phức tạp ngắn gọn, dễ hiểu",
            "Kỹ năng ví von (analogy) & cấu trúc chia ý rõ ràng",
            "B2+",
            8,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Top communicators simplify complex topics fast. Repeat: To put it simply, spaced repetition reviews words before you forget.",
                    "Học cách diễn giải khái niệm học thuật thành 1 câu sắc bén dễ hiểu: To put it simply, spaced repetition reviews words before you forget.",
                    "To put it simply spaced repetition reviews words before you forget",
                    "/tuː pʊt ɪt ˈsɪmpli speɪst ˌrepəˈtɪʃən rɪˈvjuːz wɜːrdz bɪˈfɔːr juː fərˈɡet/",
                    "In plain terms, spaced repetition nudges your memory right before a word fades.",
                    "'In plain terms' & 'nudges your memory' sinh động hơn giải thích khô khan.",
                    "To put it simply, spaced repetition reviews words before you forget.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Articulate clearly: Think of it like watering a plant steadily.",
                    "Chú ý nhịp ngắt ở 'Think of it like...' khi dùng phép so sánh: Think of it like watering a plant steadily.",
                    "Think of it like watering a plant steadily",
                    "/θɪŋk əv ɪt laɪk ˈwɔːtərɪŋ ə plænt ˈstedəli/",
                    "You can picture it like watering a plant consistently instead of drowning it all at once.",
                    "Phép ẩn dụ 'instead of drowning it all at once' giúp người nghe nhớ ngay lập tức.",
                    "Think of it like watering a plant steadily rather than all at once.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "What a vivid analogy! Now explain any study tip or science idea you know in two crisp sentences.",
                    "Hãy thử dùng cấu trúc tương tự để giải thích 1 mẹo học tập hoặc hiện tượng khoa học bạn biết:",
                    "When you teach a concept to others you understand it deeper",
                    "/wen juː tiːtʃ ə ˈkɑːnsept tuː ˈʌðərz juː ˌʌndərˈstænd ɪt ˈdiːpər/",
                    "Whenever you break an idea down for someone else, you immediately spot gaps in your own logic.",
                    "'break an idea down' & 'spot gaps in your own logic' nghe sắc sảo như TED speaker.",
                    "When you explain an idea to others, you understand it much better.",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Lock in the closing summary: The bottom line is consistency beats intensity every time.",
                    "Chốt thông điệp cực đắt giá bằng cụm 'The bottom line is...': The bottom line is consistency beats intensity every time.",
                    "The bottom line is consistency beats intensity every time",
                    "/ðə ˈbɑːtəm laɪn ɪz kənˈsɪstənsi biːts ɪnˈtensəti ˈevri taɪm/",
                    "The bottom line is that daily consistency beats last-minute intensity every single time.",
                    "'The bottom line is that...' giúp chốt ý đanh thép và gọn gàng.",
                    "The bottom line is consistency beats intensity every time.",
                ),
            ],
        ),
        track(
            "gt-c3-5",
            "cap3",
            "Handling Disagreements Professionally",
            "Phản biện lịch sự & Thuyết phục trong nhóm",
            "Cấu trúc 'I see your point, however...' giảm xung đột",
            "B2+",
            8,
            vec![
                step(
                    1,
                    "warmup",
                    "Khởi động & Câu mẫu",
                    "Strong leaders disagree respectfully without sounding defensive. Repeat: I see where you're coming from, though I see it differently.",
                    "Luyện câu mở đầu phản biện mềm mại nhưng vẫn giữ vững lập trường: I see where you're coming from, though I see it differently.",
                    "I see where you're coming from though I see it differently",
                    "/aɪ siː wer jʊr ˈkʌmɪŋ frʌm ðoʊ aɪ siː ɪt ˈdɪfərəntli/",
                    "I totally see where you're coming from, though I'd approach it from a slightly different angle.",
                    "'approach it from a slightly different angle' lịch sự và chuyên nghiệp hơn nhiều so với 'I disagree'.",
                    "I see where you're coming from, though I see it differently.",
                ),
                step(
                    2,
                    "drill",
                    "Nói theo từng câu",
                    "Watch syllable clarity in 'design phase' and 'target': If we rush the design phase, we risk missing our target.",
                    "Đọc rõ cụm 'design phase' và nhấn 'target': If we rush the design phase, we risk missing our target.",
                    "If we rush the design phase we risk missing our target",
                    "/ɪf wi rʌʃ ðə dɪˈzaɪn feɪz wi rɪsk ˈmɪsɪŋ ˈaʊər ˈtɑːrɡɪt/",
                    "If we cut corners on the design phase, we run the risk of compromising overall quality.",
                    "'cut corners' (làm ẩu để nhanh) & 'compromising overall quality' là collocation bản xứ trình độ cao.",
                    "If we rush the design phase, we risk missing our target.",
                ),
                step(
                    3,
                    "dialogue",
                    "Hội thoại dẫn dắt",
                    "Good concern! Now propose a balanced compromise that respects both speed and quality.",
                    "Hãy đề xuất một phương án trung hòa (compromise) đảm bảo cả tiến độ lẫn chất lượng nhé:",
                    "What if we test a small version first and refine it",
                    "/wʌt ɪf wi test ə smɔːl ˈvɜːrʒən fɜːrst ænd rɪˈfaɪn ɪt/",
                    "What if we pilot a lean version this week and iterate based on quick feedback?",
                    "'pilot a lean version' & 'iterate based on feedback' chuẩn ngôn ngữ startup/dự án quốc tế.",
                    "What if we test a smaller version first and refine it together?",
                ),
                step(
                    4,
                    "polish",
                    "Nâng cấp Bản xứ & Tổng kết",
                    "Finish with unifying leadership tone: Let's align on that middle ground and move forward together!",
                    "Chốt đồng thuận nhóm thật chuyên nghiệp:",
                    "Let's align on that middle ground and move forward together",
                    "/lets əˈlaɪn ɑːn ðæt ˈmɪdəl ɡraʊnd ænd muːv ˈfɔːrwərd təˈɡeðər/",
                    "Let's align on that middle ground and keep our momentum moving forward!",
                    "'align on that middle ground' thể hiện tư duy hợp tác giải quyết vấn đề.",
                    "Let's align on that middle ground and move forward together!",
                ),
            ],
        ),
    ]
}

pub fn list_guided_tutor_tracks(school_level: &str) -> Vec<GuidedTutorTrack> {
    list_all_guided_tutor_tracks()
        .into_iter()
        .filter(|t| t.school_level == school_level)
        .collect()
}

pub fn find_guided_tutor_track(track_id: &str) -> Option<GuidedTutorTrack> {
    list_all_guided_tutor_tracks()
        .into_iter()
        .find(|t| t.id == track_id)
}

pub fn pick_track_for_weakness(school_level: &str, weak_hint: Option<&str>) -> GuidedTutorTrack {
    let tracks = list_guided_tutor_tracks(school_level);
    let fallback = tracks
        .first()
        .cloned()
        .unwrap_or_else(|| list_all_guided_tutor_tracks().remove(0));

    let hint = weak_hint.unwrap_or("").to_lowercase();
    if hint.is_empty() {
        return fallback;
    }

    if hint.contains("th") || hint.contains("cafe") || hint.contains("order") || hint.contains("please") {
        if let Some(found) = tracks.iter().find(|t| t.id.ends_with("-2") || t.id.ends_with("-3")) {
            return found.clone();
        }
    }
    if hint.contains("-ed") || hint.contains("trip") || hint.contains("weekend") || hint.contains("past") {
        if let Some(found) = tracks.iter().find(|t| t.id.ends_with("-5") || t.id.ends_with("-4")) {
            return found.clone();
        }
    }
    if hint.contains("speaking") || hint.contains("pronunciation") {
        if let Some(found) = tracks.iter().find(|t| t.id.ends_with("-2")) {
            return found.clone();
        }
    }
    fallback
}

pub fn build_custom_guided_track(school_level: &str, topic: &str) -> Result<GuidedTutorTrack, String> {
    let clean = topic.trim();
    if clean.is_empty() {
        return Err("Vui lòng nhập chủ đề bạn muốn luyện nói với Gia sư.".to_string());
    }
    let safety = check_child_safety(clean, school_level);
    if !safety.allowed {
        return Err(safety.redirect_message_vi.unwrap_or_else(|| {
            "Chủ đề này chưa phù hợp môi trường học tập K-12. Em hãy chọn chủ đề tích cực nhé!"
                .to_string()
        }));
    }

    let safe_topic = if clean.chars().count() > 64 {
        clean.chars().take(64).collect::<String>()
    } else {
        clean.to_string()
    };

    let (p1, p1_native, p2, p2_native, p3, p3_native, p4, p4_native) = match school_level {
        "cap1" => (
            format!("Today let's talk about {}", safe_topic),
            format!("Hi! I'm really excited to talk about {}!", safe_topic),
            "I think it is very fun and interesting",
            "Honestly, it's super fun and cool!",
            "I want to learn more with my friends",
            "I'd love to explore more about this with my friends!",
            "Thank you for practicing with me today",
            "Thanks a bunch for practicing with me today!",
        ),
        "cap2" => (
            format!("I'd like to practice speaking about {}", safe_topic),
            format!("I'm really keen on exploring {} today.", safe_topic),
            "In my opinion this topic is useful in daily life",
            "The reason this matters to me is how practical it is day-to-day.",
            "Could you tell me how to say this more naturally",
            "How would a native speaker phrase that naturally?",
            "I feel much more confident talking about this now",
            "I feel way more confident talking through this topic now!",
        ),
        _ => (
            format!("Let's examine {} from a practical angle", safe_topic),
            format!("I'd like to unpack {} from a practical standpoint.", safe_topic),
            "One clear example shows why this matters today",
            "A concrete example really underscores why this matters today.",
            "Although there are challenges we can improve step by step",
            "While challenges remain, steady iteration leads to real progress.",
            "To sum up consistency makes our communication stronger",
            "The bottom line is that consistent practice elevates fluency.",
        ),
    };

    Ok(GuidedTutorTrack {
        id: format!("custom-{}", uuid::Uuid::new_v4()),
        school_level: school_level.to_string(),
        title: format!("Chủ đề tự chọn: {}", safe_topic),
        topic_vi: safe_topic.clone(),
        focus_skill_vi: "Nói theo mẫu, chỉnh âm từng từ & nâng cấp bản xứ".to_string(),
        cefr: match school_level {
            "cap1" => "Pre-A1 – A1",
            "cap2" => "A2 – B1",
            _ => "B1 – B2+",
        }
        .to_string(),
        estimated_minutes: 6,
        steps: vec![
            step(
                1,
                "warmup",
                "Khởi động & Câu mẫu",
                &format!("Welcome! Today our custom topic is '{}'. Listen first and repeat: {}.", safe_topic, p1),
                &format!("Chào em! Chủ đề tự chọn hôm nay là '{}'. Nghe gia sư đọc mẫu rồi nói theo nhé!", safe_topic),
                &p1,
                "/præktɪs ˈspiːkɪŋ ˈklɪrli/",
                &p1_native,
                "Mở đầu bằng cụm tự nhiên giúp người nghe thấy sự hào hứng và mạch lạc ngay.",
                &p1,
            ),
            step(
                2,
                "drill",
                "Nói theo từng câu",
                &format!("Great start! Let's focus on crisp endings and rhythm: {}.", p2),
                "Giỏi lắm! Giờ luyện nói rõ từng từ và chú ý bật âm cuối câu này nhé:",
                p2,
                "/ˈfɔːrkəs ɑːn ˈrɪðəm/",
                p2_native,
                "Thêm từ nhấn mạnh tự nhiên thay vì dùng tính từ chung chung.",
                p2,
            ),
            step(
                3,
                "dialogue",
                "Hội thoại dẫn dắt",
                &format!("Now tell me in your own words: Why does '{}' matter to you, or what do you think about it?", safe_topic),
                &format!("Bây giờ em hãy tự diễn đạt ý của mình về '{}' nhé (có thể dựa theo gợi ý bên dưới):", safe_topic),
                p3,
                "/ʃer jʊr oʊn aɪˈdiːə/",
                p3_native,
                "Dùng cấu trúc mệnh đề tự nhiên giúp câu trả lời trôi chảy và chuyên nghiệp.",
                p3,
            ),
            step(
                4,
                "polish",
                "Nâng cấp Bản xứ & Tổng kết",
                &format!("Final native polish! Repeat this confident wrap-up line: {}.", p4),
                "Bước cuối! Em lặp lại câu chốt chuẩn bản xứ để hoàn tất buổi học nhé:",
                p4,
                "/ˈneɪtɪv ˈpɑːlɪʃ/",
                p4_native,
                "Câu tổng kết gọn gàng, tự tin như người bản xứ.",
                p4_native,
            ),
        ],
    })
}

fn lookup_ipa_hint(word: &str) -> Option<&'static str> {
    let clean = word
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
        .to_lowercase();
    match clean.as_str() {
        "name" => Some("/neɪm/"),
        "drawing" => Some("/ˈdrɔːɪŋ/"),
        "cats" => Some("/kæts/"),
        "books" => Some("/bʊks/"),
        "comic" => Some("/ˈkɑːmɪk/"),
        "puppy" | "puppies" => Some("/ˈpʌpi(z)/"),
        "favorite" => Some("/ˈfeɪvərɪt/"),
        "please" => Some("/pliːz/"),
        "orange" => Some("/ˈɔːrɪndʒ/"),
        "juice" => Some("/dʒuːs/"),
        "cookies" => Some("/ˈkʊkiz/"),
        "water" => Some("/ˈwɔːtər/"),
        "thank" | "thanks" => Some("/θæŋk(s)/"),
        "there" => Some("/ðer/"),
        "people" => Some("/ˈpiːpəl/"),
        "family" => Some("/ˈfæməli/"),
        "mother" => Some("/ˈmʌðər/"),
        "father" => Some("/ˈfɑːðər/"),
        "borrow" => Some("/ˈbɑːroʊ/"),
        "pencil" => Some("/ˈpensəl/"),
        "visited" => Some("/ˈvɪzɪtɪd/"),
        "watched" => Some("/wɑːtʃt/"),
        "played" => Some("/pleɪd/"),
        "saturday" => Some("/ˈsætərdeɪ/"),
        "afternoon" => Some("/ˌæftərˈnuːn/"),
        "bookstore" => Some("/ˈbʊkstɔːr/"),
        "robotics" => Some("/roʊˈbɑːtɪks/"),
        "creatively" => Some("/kriˈeɪtɪvli/"),
        "problems" => Some("/ˈprɑːbləmz/"),
        "sandwich" => Some("/ˈsænwɪtʃ/"),
        "receipt" => Some("/rɪˈsiːt/"),
        "breathtaking" => Some("/ˈbreθteɪkɪŋ/"),
        "unforgettable" => Some("/ˌʌnfərˈɡetəbəl/"),
        "schedule" => Some("/ˈskedʒuːl/"),
        "prototype" => Some("/ˈproʊtətaɪp/"),
        "passionate" => Some("/ˈpæʃənət/"),
        "technology" => Some("/tekˈnɑːlədʒi/"),
        "perspective" => Some("/pərˈspektɪv/"),
        "efficiency" => Some("/ɪˈfɪʃənsi/"),
        "irreplaceable" => Some("/ˌɪrɪˈpleɪsəbəl/"),
        "consistency" => Some("/kənˈsɪstənsi/"),
        "intensity" => Some("/ɪnˈtensəti/"),
        "definitely" => Some("/ˈdefɪnətli/"),
        _ => None,
    }
}

pub fn evaluate_guided_tutor_turn_offline(
    input: &GuidedTutorTurnInput,
    step_def: &GuidedTutorStep,
    next_step_def: Option<&GuidedTutorStep>,
    provider_label: &str,
) -> GuidedTutorTurnResponse {
    let spoken = input.user_message.trim();
    if !spoken.is_empty() {
        let safety = check_child_safety(spoken, &input.school_level);
        if !safety.allowed {
            let safe_msg = safety.redirect_message_vi.unwrap_or_else(|| {
                "Chúng mình hãy giữ cuộc trò chuyện vui vẻ, tích cực và phù hợp lứa tuổi nhé!"
                    .to_string()
            });
            return GuidedTutorTurnResponse {
                transcript: spoken.to_string(),
                accuracy_score: 0,
                fluency_score: 0,
                word_scores: vec![],
                pronunciation_tips_vi: vec![safe_msg.clone()],
                corrected_en: None,
                native_upgrade_en: step_def.native_upgrade_en.clone(),
                native_why_vi: step_def.native_why_vi.clone(),
                teacher_reply_en: "Let's keep our English practice safe and positive! Try the sample phrase below.".to_string(),
                teacher_reply_vi: safe_msg,
                next_target_phrase_en: Some(step_def.target_phrase_en.clone()),
                next_target_ipa: Some(step_def.target_ipa.clone()),
                should_retry: true,
                step_completed: false,
                next_step_index: step_def.step_index,
                session_completed: false,
                provider_used: "safety-guard".to_string(),
            };
        }
    }

    let expected = if input.expected_phrase_en.trim().is_empty() {
        step_def.target_phrase_en.trim()
    } else {
        input.expected_phrase_en.trim()
    };

    if spoken.is_empty() {
        return GuidedTutorTurnResponse {
            transcript: String::new(),
            accuracy_score: 0,
            fluency_score: 0,
            word_scores: expected
                .split_whitespace()
                .map(|w| GuidedTutorWordScore {
                    word: w.to_string(),
                    status: "missing".to_string(),
                    ipa: lookup_ipa_hint(w).map(|s| s.to_string()),
                    tip_vi: Some("Thử đọc to rõ từ này gần micro hơn nhé.".to_string()),
                })
                .collect(),
            pronunciation_tips_vi: vec![
                "Gia sư chưa nghe thấy lời nói rõ. Bạn hãy giữ nút Mic, nói gần hơn hoặc nhập câu vừa nói để chấm từng chữ.".to_string(),
            ],
            corrected_en: Some(expected.to_string()),
            native_upgrade_en: step_def.native_upgrade_en.clone(),
            native_why_vi: step_def.native_why_vi.clone(),
            teacher_reply_en: "I didn't quite catch that—take a breath and try saying the phrase again!".to_string(),
            teacher_reply_vi: "Gia sư chưa nghe rõ câu vừa rồi — bạn hít thở nhẹ rồi đọc lại chậm rãi nhé!".to_string(),
            next_target_phrase_en: Some(expected.to_string()),
            next_target_ipa: Some(step_def.target_ipa.clone()),
            should_retry: true,
            step_completed: false,
            next_step_index: step_def.step_index,
            session_completed: false,
            provider_used: provider_label.to_string(),
        };
    }

    let is_free_dialogue = step_def.phase == "dialogue" && !input.is_respeak_mode;
    let eval = evaluate_pronunciation_offline(expected, spoken, &input.school_level, provider_label);

    let word_scores: Vec<GuidedTutorWordScore> = if is_free_dialogue && spoken.split_whitespace().count() >= 3 {
        spoken
            .split_whitespace()
            .map(|w| {
                let clean = w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
                let ipa = lookup_ipa_hint(clean).map(|s| s.to_string());
                if clean.ends_with("s") || clean.ends_with("ed") || clean.contains("th") {
                    GuidedTutorWordScore {
                        word: w.to_string(),
                        status: "exact".to_string(),
                        ipa,
                        tip_vi: Some("Chú ý bật nhẹ âm cuối / trọng âm của từ này.".to_string()),
                    }
                } else {
                    GuidedTutorWordScore {
                        word: w.to_string(),
                        status: "exact".to_string(),
                        ipa,
                        tip_vi: None,
                    }
                }
            })
            .collect()
    } else {
        eval.word_scores
            .into_iter()
            .map(|ws| GuidedTutorWordScore {
                ipa: lookup_ipa_hint(&ws.word).map(|s| s.to_string()),
                word: ws.word,
                status: ws.status,
                tip_vi: ws.tip_vi,
            })
            .collect()
    };

    let effective_accuracy = if is_free_dialogue && spoken.split_whitespace().count() >= 4 {
        eval.accuracy_score.max(82)
    } else {
        eval.accuracy_score
    };
    let effective_fluency = if is_free_dialogue && spoken.split_whitespace().count() >= 4 {
        eval.fluency_score.max(84)
    } else {
        eval.fluency_score
    };

    let corrected_en = if effective_accuracy < 92 && !is_free_dialogue {
        Some(expected.to_string())
    } else if spoken.split_whitespace().count() <= 3 {
        Some(step_def.model_hint_en.clone())
    } else {
        None
    };

    let passed_threshold = effective_accuracy >= 78 || input.attempt_in_step >= 2 || input.is_respeak_mode;
    let should_retry = !passed_threshold;

    let (step_completed, next_step_index, session_completed) = if should_retry {
        (false, step_def.step_index, false)
    } else if let Some(nxt) = next_step_def {
        (true, nxt.step_index, false)
    } else {
        (true, step_def.step_index, true)
    };

    let (teacher_reply_en, teacher_reply_vi, next_phrase, next_ipa) = if should_retry {
        (
            format!("Nice effort! Watch the highlighted words and say it one more time: {}", expected),
            format!("Cố gắng tốt lắm! Bạn xem các từ tô màu vàng/đỏ rồi đọc chậm lại một lượt nữa cho tròn âm nhé: \"{}\"", expected),
            Some(expected.to_string()),
            Some(step_def.target_ipa.clone()),
        )
    } else if input.is_respeak_mode {
        if let Some(nxt) = next_step_def {
            (
                format!("Spot on! That sounded super natural. Let's move to Step {}: {}", nxt.step_index, nxt.teacher_prompt_en),
                format!("Chuẩn bản xứ luôn! Giờ mình sang Bước {} — {}: {}", nxt.step_index, nxt.title_vi, nxt.teacher_prompt_vi),
                Some(nxt.target_phrase_en.clone()),
                Some(nxt.target_ipa.clone()),
            )
        } else {
            (
                "Bravo! You nailed the native version and completed this entire guided session!".to_string(),
                "Xuất sắc! Bạn đã nói chuẩn câu bản xứ và hoàn thành trọn vẹn lộ trình buổi học hôm nay!".to_string(),
                None,
                None,
            )
        }
    } else if let Some(nxt) = next_step_def {
        (
            format!("Well done! Look at the Native Upgrade card if you'd like to re-speak it, or let's continue to Step {}: {}", nxt.step_index, nxt.teacher_prompt_en),
            format!("Làm tốt lắm! Bạn có thể bấm 'Nói lại câu bản xứ' để luyện nâng cấp, hoặc tiếp tục Bước {}: {}", nxt.step_index, nxt.teacher_prompt_vi),
            Some(nxt.target_phrase_en.clone()),
            Some(nxt.target_ipa.clone()),
        )
    } else {
        (
            "Fantastic work! You finished all 4 steps—try repeating the native polish line once or wrap up to claim your XP!".to_string(),
            "Tuyệt vời! Bạn đã đi qua đủ 4 chặng. Hãy nói lại câu chuẩn bản xứ một lần nữa hoặc bấm Hoàn thành để nhận XP!".to_string(),
            None,
            None,
        )
    };

    GuidedTutorTurnResponse {
        transcript: spoken.to_string(),
        accuracy_score: effective_accuracy,
        fluency_score: effective_fluency,
        word_scores,
        pronunciation_tips_vi: eval.vietnamese_tips,
        corrected_en,
        native_upgrade_en: step_def.native_upgrade_en.clone(),
        native_why_vi: step_def.native_why_vi.clone(),
        teacher_reply_en,
        teacher_reply_vi,
        next_target_phrase_en: next_phrase,
        next_target_ipa: next_ipa,
        should_retry,
        step_completed,
        next_step_index,
        session_completed,
        provider_used: provider_label.to_string(),
    }
}

pub fn parse_guided_tutor_json(
    val: &Value,
    fallback: GuidedTutorTurnResponse,
    current_step: &GuidedTutorStep,
    next_step: Option<&GuidedTutorStep>,
    provider_used: &str,
) -> GuidedTutorTurnResponse {
    let transcript = val["transcript"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback.transcript.clone());

    let accuracy_score = val["accuracyScore"]
        .as_i64()
        .map(|n| n.clamp(0, 100) as i32)
        .unwrap_or(fallback.accuracy_score);

    let fluency_score = val["fluencyScore"]
        .as_i64()
        .map(|n| n.clamp(0, 100) as i32)
        .unwrap_or(fallback.fluency_score);

    let word_scores: Vec<GuidedTutorWordScore> = val["wordScores"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let word = item["word"].as_str()?.trim().to_string();
                    if word.is_empty() {
                        return None;
                    }
                    let status_raw = item["status"].as_str().unwrap_or("exact");
                    let status = match status_raw {
                        "exact" | "close" | "missing" | "stress_issue" => status_raw.to_string(),
                        _ => "close".to_string(),
                    };
                    Some(GuidedTutorWordScore {
                        ipa: item["ipa"]
                            .as_str()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .or_else(|| lookup_ipa_hint(&word).map(|s| s.to_string())),
                        word,
                        status,
                        tip_vi: item["tipVi"]
                            .as_str()
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty()),
                    })
                })
                .collect()
        })
        .filter(|v: &Vec<GuidedTutorWordScore>| !v.is_empty())
        .unwrap_or(fallback.word_scores);

    let pronunciation_tips_vi: Vec<String> = val["pronunciationTipsVi"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or(fallback.pronunciation_tips_vi);

    let corrected_en = val["correctedEn"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("null"))
        .or(fallback.corrected_en);

    let native_upgrade_en = val["nativeUpgradeEn"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.native_upgrade_en);

    let native_why_vi = val["nativeWhyVi"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.native_why_vi);

    let teacher_reply_en = val["teacherReplyEn"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.teacher_reply_en);

    let teacher_reply_vi = val["teacherReplyVi"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback.teacher_reply_vi);

    let should_retry = val["shouldRetry"].as_bool().unwrap_or(fallback.should_retry);

    let (step_completed, next_step_index, session_completed, next_target_phrase_en, next_target_ipa) =
        if should_retry {
            (
                false,
                current_step.step_index,
                false,
                Some(current_step.target_phrase_en.clone()),
                Some(current_step.target_ipa.clone()),
            )
        } else if let Some(nxt) = next_step {
            (
                true,
                nxt.step_index,
                false,
                Some(nxt.target_phrase_en.clone()),
                Some(nxt.target_ipa.clone()),
            )
        } else {
            (true, current_step.step_index, true, None, None)
        };

    GuidedTutorTurnResponse {
        transcript,
        accuracy_score,
        fluency_score,
        word_scores,
        pronunciation_tips_vi,
        corrected_en,
        native_upgrade_en,
        native_why_vi,
        teacher_reply_en,
        teacher_reply_vi,
        next_target_phrase_en,
        next_target_ipa,
        should_retry,
        step_completed,
        next_step_index,
        session_completed,
        provider_used: provider_used.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn guided_tutor_has_15_tracks_across_3_levels_with_4_steps_each() {
        let all = list_all_guided_tutor_tracks();
        assert_eq!(all.len(), 15);
        for level in ["cap1", "cap2", "cap3"] {
            let subset = list_guided_tutor_tracks(level);
            assert_eq!(subset.len(), 5);
            for t in subset {
                assert_eq!(t.steps.len(), 4);
                assert_eq!(t.steps[0].phase, "warmup");
                assert_eq!(t.steps[1].phase, "drill");
                assert_eq!(t.steps[2].phase, "dialogue");
                assert_eq!(t.steps[3].phase, "polish");
            }
        }
    }

    #[test]
    fn custom_guided_track_enforces_child_safety() {
        let blocked = build_custom_guided_track("cap1", "talk about heroin and cocaine");
        assert!(blocked.is_err());

        let allowed = build_custom_guided_track("cap2", "School Science Fair");
        assert!(allowed.is_ok());
        let tr = allowed.unwrap();
        assert_eq!(tr.steps.len(), 4);
    }

    #[test]
    fn offline_guided_turn_evaluates_words_and_state_transitions() {
        let tracks = list_guided_tutor_tracks("cap1");
        let t = &tracks[0];
        let step1 = &t.steps[0];
        let step2 = &t.steps[1];

        let poor_turn = evaluate_guided_tutor_turn_offline(
            &GuidedTutorTurnInput {
                session_id: "s1".into(),
                profile_id: "p1".into(),
                school_level: "cap1".into(),
                track_id: t.id.clone(),
                step_index: 1,
                attempt_in_step: 1,
                is_respeak_mode: false,
                expected_phrase_en: step1.target_phrase_en.clone(),
                user_message: "hello".into(),
                audio_base64: None,
                audio_mime_type: None,
            },
            step1,
            Some(step2),
            "offline",
        );
        assert!(poor_turn.should_retry);
        assert!(!poor_turn.step_completed);
        assert_eq!(poor_turn.next_step_index, 1);

        let good_turn = evaluate_guided_tutor_turn_offline(
            &GuidedTutorTurnInput {
                session_id: "s1".into(),
                profile_id: "p1".into(),
                school_level: "cap1".into(),
                track_id: t.id.clone(),
                step_index: 1,
                attempt_in_step: 1,
                is_respeak_mode: false,
                expected_phrase_en: step1.target_phrase_en.clone(),
                user_message: step1.target_phrase_en.clone(),
                audio_base64: None,
                audio_mime_type: None,
            },
            step1,
            Some(step2),
            "offline",
        );
        assert!(!good_turn.should_retry);
        assert!(good_turn.step_completed);
        assert_eq!(good_turn.next_step_index, 2);
        assert!(good_turn.word_scores.iter().all(|w| w.status == "exact"));
    }

    #[test]
    fn parses_four_layer_guided_tutor_json() {
        let t = &list_guided_tutor_tracks("cap3")[0];
        let fallback = evaluate_guided_tutor_turn_offline(
            &GuidedTutorTurnInput {
                session_id: "s1".into(),
                profile_id: "p1".into(),
                school_level: "cap3".into(),
                track_id: t.id.clone(),
                step_index: 1,
                attempt_in_step: 1,
                is_respeak_mode: false,
                expected_phrase_en: t.steps[0].target_phrase_en.clone(),
                user_message: "I am high school student passionate about technology".into(),
                audio_base64: None,
                audio_mime_type: None,
            },
            &t.steps[0],
            Some(&t.steps[1]),
            "gemini",
        );

        let val = json!({
            "transcript": "I am high school student passionate about technology",
            "accuracyScore": 86,
            "fluencyScore": 84,
            "wordScores": [
                { "word": "passionate", "status": "stress_issue", "ipa": "/ˈpæʃənət/", "tipVi": "Nhấn âm đầu PA-shuh-nət." }
            ],
            "pronunciationTipsVi": ["Nhấn rõ trọng âm ở 'passionate' và thêm 'a' trước 'high school student'."],
            "correctedEn": "I'm a high school student passionate about technology.",
            "nativeUpgradeEn": "I'm a high school junior with a strong passion for tech-driven projects.",
            "nativeWhyVi": "Cách dùng 'with a strong passion for' chuyên nghiệp và tự nhiên khi phỏng vấn.",
            "teacherReplyEn": "Great energy! Watch the article 'a' and try the native version!",
            "teacherReplyVi": "Rất tự tin! Chú ý mạo từ 'a' và thử nói lại câu bản xứ nhé!",
            "shouldRetry": false
        });

        let parsed = parse_guided_tutor_json(
            &val,
            fallback,
            &t.steps[0],
            Some(&t.steps[1]),
            "gemini-voice:gemini-2.5-flash",
        );
        assert_eq!(parsed.accuracy_score, 86);
        assert_eq!(parsed.word_scores[0].status, "stress_issue");
        assert_eq!(
            parsed.corrected_en.as_deref(),
            Some("I'm a high school student passionate about technology.")
        );
        assert_eq!(parsed.provider_used, "gemini-voice:gemini-2.5-flash");
    }
}
