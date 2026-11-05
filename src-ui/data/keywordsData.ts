export interface KeywordItem {
  id: string;
  name: string;
  equivalent: string;
  desc: string;
  albumYear?: string;
  category: 'core' | 'flow' | 'types' | 'error';
  exampleSnippet: string;
}

export const KEYWORDS_DATA: KeywordItem[] = [
  {
    id: 'sahar_sahar',
    name: 'sahar_sahar',
    equivalent: 'main()',
    desc: 'الدالة الرئيسية ونقطة الانطلاق لتنفيذ البرنامج. مستوحاة من ألبوم انطلاقتها التاريخي الأول لعام 1991.',
    albumYear: 'ألبوم 1991',
    category: 'core',
    exampleSnippet: 'melhem sahar_sahar() { ... }'
  },
  {
    id: 'khayala',
    name: 'khayala',
    equivalent: 'let / var',
    desc: 'تعريف متغير ديناميكي قابل للتغيير وإعادة الإسناد. مستوحاة من أغنيتها وألبومها الخالد "خيالة" لعام 2001.',
    albumYear: 'ألبوم 2001',
    category: 'types',
    exampleSnippet: 'khayala counter = 0;'
  },
  {
    id: 'nour_el_shams',
    name: 'nour_el_shams',
    equivalent: 'const',
    desc: 'تعريف الثوابت غير القابلة للتغيير. مستوحاة من النجاح العربي والعالمي المكتسح لأغنية وألبوم "نور الشمس" لعام 1999.',
    albumYear: 'ألبوم 1999',
    category: 'types',
    exampleSnippet: 'nour_el_shams PI = 3.14159;'
  },
  {
    id: 'melhem',
    name: 'melhem',
    equivalent: 'function / def',
    desc: 'تعريف الدوال والوظائف البرمجية المستقلة. سميت تقديراً وشكراً للملحن والموزع اللبناني المبدع ملحم أبو شديد.',
    albumYear: 'تحية فنية',
    category: 'core',
    exampleSnippet: 'melhem ghani(song) { ... }'
  },
  {
    id: 'daqet_galbi',
    name: 'daqet_galbi',
    equivalent: 'print() / console.log',
    desc: 'أمر الطباعة والمخرجات لعرض النتائج في الطرفية ووحدة التحكم، من نبض أغنيتها الحماسية الشهيرة "دقت قلبي".',
    albumYear: 'أغنية شهيرة',
    category: 'core',
    exampleSnippet: 'daqet_galbi("أهلاً بكم في باسكاليلانغ!");'
  },
  {
    id: 'jarrib_samah',
    name: 'jarrib & samah',
    equivalent: 'try / catch',
    desc: 'كتلة معالجة الأخطاء البرمجية (جرّب ثم سامح). تعكس الرقي والتسامح وتجاوز الاستثناءات بسلاسة.',
    albumYear: 'فلسفة لغوية',
    category: 'error',
    exampleSnippet: 'jarrib { ... } samah (e) { ... }'
  },
  {
    id: 'bas_walla',
    name: 'bas & walla',
    equivalent: 'if / else',
    desc: 'التحقق الشرطي والتفرع المنطقي بأسلوب لبناني أصيل: "بس" للشرط و"والا" للفرع البديل.',
    albumYear: 'تراكيب نحوية',
    category: 'flow',
    exampleSnippet: 'bas (x > 10) { ... } walla { ... }'
  },
  {
    id: 'sahar',
    name: 'sahar',
    equivalent: 'while (loop)',
    desc: 'حلقات التكرار المستمرة طالما الشرط محقق. السهر المستمر في فضاء الكود والألحان.',
    albumYear: 'حلقات تكرارية',
    category: 'flow',
    exampleSnippet: 'sahar (index < 5) { index = index + 1; }'
  },
  {
    id: 'hobbi_mesh_haky',
    name: 'hobbi_mesh_haky',
    equivalent: 'assert()',
    desc: 'التأكيد البرمجي الصارم (حبي مش حكي). فحص صحة الشروط البرمجية وإيقاف التنفيذ عند الخطأ.',
    albumYear: 'أغنية مميزة',
    category: 'error',
    exampleSnippet: 'hobbi_mesh_haky(user_valid == akid);'
  },
  {
    id: 'akid_mesh_akid',
    name: 'akid & mesh_akid',
    equivalent: 'true & false',
    desc: 'القيم المنطقية البولينية الصريحة للتعبير عن الصواب والخطأ بكل وضوح وثقة.',
    albumYear: 'أنواع البيانات',
    category: 'types',
    exampleSnippet: 'khayala active = akid;'
  },
  {
    id: 'fadi',
    name: 'fadi',
    equivalent: 'null / None / nil',
    desc: 'القيمة الفارغة أو المعدومة في الأنظمة البرمجية، متوافقة ومترجمة إلى كافة اللغات الـ 13 بدقة.',
    albumYear: 'أنواع البيانات',
    category: 'types',
    exampleSnippet: 'khayala result = fadi;'
  },
  {
    id: 'raja3',
    name: 'raja3',
    equivalent: 'return',
    desc: 'إرجاع القيمة أو النتيجة النهائية من داخل الدوال البرمجية إلى مكان الاستدعاء.',
    albumYear: 'أوامر التحكم',
    category: 'flow',
    exampleSnippet: 'raja3 total_notes;'
  }
];
