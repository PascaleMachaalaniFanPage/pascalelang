export interface TargetLanguage {
  id: string;
  name: string;
  tag: string;
  category: 'interpreted' | 'compiled' | 'vm' | 'shell';
  badgeColor: string;
  description: string;
  executionSnippet: string;
}

export const TARGETS_DATA: TargetLanguage[] = [
  {
    id: 'python',
    name: 'Python',
    tag: 'بايثون 3.x القياسي',
    category: 'interpreted',
    badgeColor: 'from-amber-500/20 to-emerald-500/20 border-amber-500/40 text-amber-300',
    description: 'ترجمة ديناميكية سلسة تتكامل مع منظومة بايثون 3، مع دعم العمليات الحسابية والاستثناءات.',
    executionSnippet: 'pascalelang run app.paslang --target python'
  },
  {
    id: 'javascript',
    name: 'JavaScript',
    tag: 'Node.js وبيئات الويب',
    category: 'interpreted',
    badgeColor: 'from-yellow-500/20 to-amber-500/20 border-yellow-500/40 text-yellow-300',
    description: 'كود ES6 قياسي عالي السرعة جاهز للعمل على المتصفحات أو خوادم Node.js وBun مباشرة.',
    executionSnippet: 'pascalelang run app.paslang --target javascript'
  },
  {
    id: 'typescript',
    name: 'TypeScript',
    tag: 'تايب سكريبت المتين',
    category: 'interpreted',
    badgeColor: 'from-blue-500/20 to-cyan-500/20 border-blue-500/40 text-blue-300',
    description: 'صياغة مدعومة بتعيينات الأنواع والتوافق الكامل مع أدوات التحقق التلقائي.',
    executionSnippet: 'pascalelang run app.paslang --target typescript'
  },
  {
    id: 'rust',
    name: 'Rust',
    tag: 'رست الآمن والسريع',
    category: 'compiled',
    badgeColor: 'from-orange-500/20 to-red-500/20 border-orange-500/40 text-orange-300',
    description: 'كود Rust حديث يستخدم نمط Val المخصص لتمثيل التنوع الديناميكي وأمان الذاكرة التام.',
    executionSnippet: 'pascalelang run app.paslang --target rust'
  },
  {
    id: 'go',
    name: 'Go',
    tag: 'لغة جو السريعة',
    category: 'compiled',
    badgeColor: 'from-cyan-500/20 to-teal-500/20 border-cyan-500/40 text-cyan-300',
    description: 'توليد حزم Go قياسية تعتمد على واجهات interface{} ومعالجات panic/recover الذكية.',
    executionSnippet: 'pascalelang run app.paslang --target go'
  },
  {
    id: 'bash',
    name: 'Bash Shell',
    tag: 'شاشات الأوامر الصافية',
    category: 'shell',
    badgeColor: 'from-emerald-500/20 to-green-500/20 border-emerald-500/40 text-emerald-300',
    description: 'إنجاز هندسي فريد: يعمل دون أي أدوات خارجية (Zero-external deps)، عبر دوال Shell مدمجة فقط.',
    executionSnippet: 'pascalelang run app.paslang --target bash'
  },
  {
    id: 'cpp',
    name: 'C++20',
    tag: 'سي بلس بلس المعياري',
    category: 'compiled',
    badgeColor: 'from-blue-600/20 to-indigo-600/20 border-blue-600/40 text-blue-300',
    description: 'توليد شفرة C++20 معمارية حديثة مع محاكي أنواع ديناميكي قوي وسرعة تنفيذ خيالية.',
    executionSnippet: 'pascalelang run app.paslang --target cpp'
  },
  {
    id: 'java',
    name: 'Java',
    tag: 'بيئة JVM الشاملة',
    category: 'vm',
    badgeColor: 'from-red-500/20 to-amber-500/20 border-red-500/40 text-red-300',
    description: 'أصناف Java 17+ كاملة التكوين قابلة للتشغيل المباشر عبر Java Runtime Environment.',
    executionSnippet: 'pascalelang run app.paslang --target java'
  },
  {
    id: 'csharp',
    name: 'C# (Mono)',
    tag: 'منظومة دوت نت و Mono',
    category: 'vm',
    badgeColor: 'from-purple-500/20 to-violet-500/20 border-purple-500/40 text-purple-300',
    description: 'توليد فئات C# نقية متوافقة مع مجمع Mono وبيئة .NET Core الحديثة.',
    executionSnippet: 'pascalelang run app.paslang --target csharp'
  },
  {
    id: 'php',
    name: 'PHP',
    tag: 'بي إتش بي للويب والخوادم',
    category: 'interpreted',
    badgeColor: 'from-indigo-500/20 to-purple-500/20 border-indigo-500/40 text-indigo-300',
    description: 'سكربتات PHP 8+ نظيفة متلائمة مع كافة خوادم الويب واستضافات الـ Cloud.',
    executionSnippet: 'pascalelang run app.paslang --target php'
  },
  {
    id: 'ruby',
    name: 'Ruby',
    tag: 'روبي السلسة والشاعرية',
    category: 'interpreted',
    badgeColor: 'from-rose-500/20 to-red-500/20 border-rose-500/40 text-rose-300',
    description: 'تكامل طبيعي بين شاعرية باسكاليلانغ وبلاغة لغة روبي ومرونتها الديناميكية العالية.',
    executionSnippet: 'pascalelang run app.paslang --target ruby'
  },
  {
    id: 'kotlin',
    name: 'Kotlin',
    tag: 'كوتلن الحديثة لتطبيقات أندرويد',
    category: 'vm',
    badgeColor: 'from-violet-500/20 to-fuchsia-500/20 border-violet-500/40 text-violet-300',
    description: 'شفرة Kotlin عصرية تدعم التعبيرات المختصرة والأمان المتقدم من استثناءات الفراغ.',
    executionSnippet: 'pascalelang run app.paslang --target kotlin'
  },
  {
    id: 'dart',
    name: 'Dart',
    tag: 'دارت وبيئة فلاتر',
    category: 'compiled',
    badgeColor: 'from-sky-500/20 to-blue-500/20 border-sky-500/40 text-sky-300',
    description: 'كود Dart نقي ومكتوب بدقة لسهولة الدمج مع تطبيقات الـ Multi-platform وفلاتر.',
    executionSnippet: 'pascalelang run app.paslang --target dart'
  }
];
