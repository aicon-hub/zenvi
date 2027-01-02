//! The words the first run shows, in the languages this build ships.
//!
//! Keys rather than literals, so a missing translation is a compile-time list
//! and a test rather than a screen someone finds in English by accident. A
//! language with no entry falls back to English and the interface labels it
//! Beta, which is what the language catalogue already says.
//!
//! The Malayalam here is written by the person who wrote this file, not by a
//! native speaker. It is labelled Beta for that reason, and a native check
//! before it is called Tested is a condition, not a nicety.

use crate::i18n;

/// Every string the first run needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    LanguageTitle,
    NameTitle,
    NameHint,
    CountryTitle,
    CurrencyTitle,
    ModeTitle,
    ModeLocal,
    ModeCloud,
    CloudNeedsKey,
    ModelTitle,
    ModelFits,
    ModelDoesNotFit,
    ModelUnknown,
    DoneTitle,
    BetaNote,
    TabHome,
    TabChat,
    TabMemory,
    TabTasks,
    TabYou,
    StateNoModel,
    StateLocal,
    HomeGreeting,
    HomePromise,
    HomeAskHint,
    HomeNotBuilt,
    HomeFooter,
    SettingsEngineToggle,
    SettingsAppearance,
    SettingsTextSize,
    SettingsHighContrast,
    SettingsDiagnostics,
    SettingsModels,
    ChatGreeting,
    ChatAskHint,
    ChatSend,
    ChatStartup,
    ChatHide,
    ChatNoLog,
    SetupNotBuilt,
    SetupOtherLanguages,
    SetupContinue,
    CountryHint,
    CurrencyHint,
    MemoryNotBuilt,
    TasksNotBuilt,
    LedgerNotBuilt,
    DiagTitle,
    DiagCopy,
    DiagProbe,
    DiagRequests,
    MemoryEmpty,
    MemoryHint,
    MemoryAdd,
    MemoryDelete,
    TasksEmpty,
    TasksHint,
    TasksAdd,
    TasksDone,
    TasksReopen,
    TasksDelete,
    LedgerNeeds,
    LedgerProvenance,
    DataTitle,
    DataCounts,
    DataDelete,
    DataConfirm,
    DataDeleted,
    DataExport,
    DataExportWarning,
    DataExported,
    StageLoading,
    StageAsking,
    ModelTooBig,
    ModelOutOfMemory,
    FirstWords,
    SpeedLocal,
}

/// Every key, so a test can walk them all.
pub const ALL: &[Key] = &[
    Key::LanguageTitle,
    Key::NameTitle,
    Key::NameHint,
    Key::CountryTitle,
    Key::CurrencyTitle,
    Key::ModeTitle,
    Key::ModeLocal,
    Key::ModeCloud,
    Key::CloudNeedsKey,
    Key::ModelTitle,
    Key::ModelFits,
    Key::ModelDoesNotFit,
    Key::ModelUnknown,
    Key::DoneTitle,
    Key::BetaNote,
    Key::TabHome,
    Key::TabChat,
    Key::TabMemory,
    Key::TabTasks,
    Key::TabYou,
    Key::StateNoModel,
    Key::StateLocal,
    Key::HomeGreeting,
    Key::HomePromise,
    Key::HomeAskHint,
    Key::HomeNotBuilt,
    Key::HomeFooter,
    Key::SettingsEngineToggle,
    Key::SettingsAppearance,
    Key::SettingsTextSize,
    Key::SettingsHighContrast,
    Key::SettingsDiagnostics,
    Key::SettingsModels,
    Key::ChatGreeting,
    Key::ChatAskHint,
    Key::ChatSend,
    Key::ChatStartup,
    Key::ChatHide,
    Key::ChatNoLog,
    Key::SetupNotBuilt,
    Key::SetupOtherLanguages,
    Key::SetupContinue,
    Key::CountryHint,
    Key::CurrencyHint,
    Key::MemoryNotBuilt,
    Key::TasksNotBuilt,
    Key::LedgerNotBuilt,
    Key::DiagTitle,
    Key::DiagCopy,
    Key::DiagProbe,
    Key::DiagRequests,
    Key::MemoryEmpty,
    Key::MemoryHint,
    Key::MemoryAdd,
    Key::MemoryDelete,
    Key::TasksEmpty,
    Key::TasksHint,
    Key::TasksAdd,
    Key::TasksDone,
    Key::TasksReopen,
    Key::TasksDelete,
    Key::LedgerNeeds,
    Key::LedgerProvenance,
    Key::DataTitle,
    Key::DataCounts,
    Key::DataDelete,
    Key::DataConfirm,
    Key::DataDeleted,
    Key::DataExport,
    Key::DataExportWarning,
    Key::DataExported,
    Key::StageLoading,
    Key::StageAsking,
    Key::ModelTooBig,
    Key::ModelOutOfMemory,
    Key::FirstWords,
    Key::SpeedLocal,
];

impl Key {
    /// The key as it appears in a test failure, so a missing one can be found.
    pub fn code(self) -> &'static str {
        match self {
            Key::LanguageTitle => "first_run.language.title",
            Key::NameTitle => "first_run.name.title",
            Key::NameHint => "first_run.name.hint",
            Key::CountryTitle => "first_run.country.title",
            Key::CurrencyTitle => "first_run.currency.title",
            Key::ModeTitle => "first_run.mode.title",
            Key::ModeLocal => "first_run.mode.local",
            Key::ModeCloud => "first_run.mode.cloud",
            Key::CloudNeedsKey => "first_run.cloud.needs_key",
            Key::ModelTitle => "first_run.model.title",
            Key::ModelFits => "first_run.model.fits",
            Key::ModelDoesNotFit => "first_run.model.does_not_fit",
            Key::ModelUnknown => "first_run.model.unknown",
            Key::DoneTitle => "first_run.done.title",
            Key::BetaNote => "first_run.beta.note",
            Key::TabHome => "nav.home",
            Key::TabChat => "nav.chat",
            Key::TabMemory => "nav.memory",
            Key::TabTasks => "nav.tasks",
            Key::TabYou => "nav.you",
            Key::StateNoModel => "state.no_model",
            Key::StateLocal => "state.local",
            Key::HomeGreeting => "home.greeting",
            Key::HomePromise => "home.promise",
            Key::HomeAskHint => "home.ask_hint",
            Key::HomeNotBuilt => "home.not_built",
            Key::HomeFooter => "home.footer",
            Key::SettingsEngineToggle => "settings.engine.toggle",
            Key::SettingsAppearance => "settings.appearance",
            Key::SettingsTextSize => "settings.text_size",
            Key::SettingsHighContrast => "settings.high_contrast",
            Key::SettingsDiagnostics => "settings.diagnostics",
            Key::SettingsModels => "settings.models",
            Key::ChatGreeting => "chat.greeting",
            Key::ChatAskHint => "chat.ask_hint",
            Key::ChatSend => "chat.send",
            Key::ChatStartup => "chat.startup",
            Key::ChatHide => "chat.hide",
            Key::ChatNoLog => "chat.no_log",
            Key::SetupNotBuilt => "first_run.not_built",
            Key::SetupOtherLanguages => "first_run.other_languages",
            Key::SetupContinue => "first_run.continue",
            Key::CountryHint => "first_run.country.hint",
            Key::CurrencyHint => "first_run.currency.hint",
            Key::MemoryNotBuilt => "memory.not_built",
            Key::TasksNotBuilt => "tasks.not_built",
            Key::LedgerNotBuilt => "ledger.not_built",
            Key::DiagTitle => "diagnostics.title",
            Key::DiagCopy => "diagnostics.copy",
            Key::DiagProbe => "diagnostics.probe",
            Key::DiagRequests => "diagnostics.requests",
            Key::MemoryEmpty => "memory.empty",
            Key::MemoryHint => "memory.hint",
            Key::MemoryAdd => "memory.add",
            Key::MemoryDelete => "memory.delete",
            Key::TasksEmpty => "tasks.empty",
            Key::TasksHint => "tasks.hint",
            Key::TasksAdd => "tasks.add",
            Key::TasksDone => "tasks.done",
            Key::TasksReopen => "tasks.reopen",
            Key::TasksDelete => "tasks.delete",
            Key::LedgerNeeds => "ledger.needs",
            Key::LedgerProvenance => "ledger.provenance",
            Key::DataTitle => "data.title",
            Key::DataCounts => "data.counts",
            Key::DataDelete => "data.delete",
            Key::DataConfirm => "data.confirm",
            Key::DataDeleted => "data.deleted",
            Key::DataExport => "data.export",
            Key::DataExportWarning => "data.export_warning",
            Key::DataExported => "data.exported",
            Key::StageLoading => "engine.stage.loading",
            Key::StageAsking => "engine.stage.asking",
            Key::ModelTooBig => "model.too_big",
            Key::ModelOutOfMemory => "model.out_of_memory",
            Key::FirstWords => "chat.first_words",
            Key::SpeedLocal => "chat.speed_local",
        }
    }

    pub fn english(self) -> &'static str {
        match self {
            Key::LanguageTitle => "Choose your language",
            Key::NameTitle => "What should Zenvi call you?",
            Key::NameHint => "Your name",
            Key::CountryTitle => "Which country are you in?",
            Key::CurrencyTitle => "Which currency do you use?",
            Key::ModeTitle => "How should it answer?",
            Key::ModeLocal => "On this device. Nothing leaves it unless you send it.",
            Key::ModeCloud => "Through a service, with your own key.",
            Key::CloudNeedsKey => "Add your key before choosing this.",
            Key::ModelTitle => "Choose a model",
            Key::ModelFits => "Fits this device",
            Key::ModelDoesNotFit => "Too large for this device",
            Key::ModelUnknown => "This device did not report its memory, so this is not checked",
            Key::DoneTitle => "Ready",
            Key::BetaNote => "This language is in beta: some text may still be in English.",
            Key::TabHome => "Home",
            Key::TabChat => "Chat",
            Key::TabMemory => "Memory",
            Key::TabTasks => "Tasks",
            Key::TabYou => "You",
            Key::StateNoModel => "No model",
            Key::StateLocal => "Local",
            Key::HomeGreeting => "Hello",
            Key::HomePromise => "Everything here runs on this phone. Nothing leaves it unless you send it.",
            Key::HomeAskHint => "Ask anything",
            Key::HomeNotBuilt => "Not built yet: voice and reading a PDF.",
            Key::HomeFooter => "No account. No telemetry. Nothing leaves this phone unless you send it.",
            Key::SettingsEngineToggle => "Use the local engine (experimental)",
            Key::SettingsAppearance => "Appearance",
            Key::SettingsTextSize => "Text size",
            Key::SettingsHighContrast => "High contrast",
            Key::SettingsDiagnostics => "Diagnostics and request log",
            Key::SettingsModels => "Models",
            Key::ChatGreeting => "Zenvi. Everything here runs on this machine.",
            Key::ChatAskHint => "Ask Zenvi",
            Key::ChatSend => "Send",
            Key::ChatStartup => "Startup",
            Key::ChatHide => "Hide",
            Key::ChatNoLog => "no log file could be opened",
            Key::SetupNotBuilt => "This question's screen is not built yet. The answer is saved as you give it.",
            Key::SetupOtherLanguages => "Other languages are not offered yet: this build has no words for them yet, or cannot draw their script correctly.",
            Key::SetupContinue => "Continue",
            Key::CountryHint => "Two letters, like IN for India",
            Key::CurrencyHint => "Three letters, like INR for the rupee",
            Key::MemoryNotBuilt => "Memory: not built yet",
            Key::TasksNotBuilt => "Tasks: not built yet",
            Key::LedgerNotBuilt => "Green Ledger: the arithmetic is tested, the screen is not built yet",
            Key::DiagTitle => "Diagnostics",
            Key::DiagCopy => "Copy",
            Key::DiagProbe => "Probe the engine",
            Key::DiagRequests => "Requests:",
            Key::MemoryEmpty => "Nothing is saved yet. What you add here is what the assistant is allowed to recall.",
            Key::MemoryHint => "Something to remember",
            Key::MemoryAdd => "Add",
            Key::MemoryDelete => "Delete",
            Key::TasksEmpty => "Nothing on the list. Add the first thing here.",
            Key::TasksHint => "Something to do",
            Key::TasksAdd => "Add",
            Key::TasksDone => "Done",
            Key::TasksReopen => "Put back",
            Key::TasksDelete => "Delete",
            Key::LedgerNeeds => "What this needs: a run with a model on this phone, a server speed and power for the comparison, the water and grid constants, and your electricity price. Every line says unknown and why until all of it is there.",
            Key::LedgerProvenance => "Provenance:",
            Key::DataTitle => "Your data",
            Key::DataCounts => "Memories: {}   Tasks: {}   Ledger figures: {}",
            Key::DataDelete => "Delete everything",
            Key::DataConfirm => "Tap again to delete everything. This cannot be undone.",
            Key::DataDeleted => "Deleted.",
            Key::DataExport => "Export as plain text",
            Key::DataExportWarning => "The export is not encrypted. Anyone who can read the file can read everything in it.",
            Key::DataExported => "Exported to {}",
            Key::StageLoading => "Loading the engine and the model. This can take a minute on a phone.",
            Key::StageAsking => "Asking the model.",
            Key::ModelTooBig => "This model is {} and it does not fit in the memory this device has free. Choose a smaller model.",
            Key::ModelOutOfMemory => "The device ran out of memory while loading this model. Choose a smaller model and try again.",
            Key::FirstWords => "First words after {} ms.",
            Key::SpeedLocal => "{} pieces a second, on this device.",
        }
    }

    /// Malayalam, or `None` when it has not been written yet.
    pub fn malayalam(self) -> Option<&'static str> {
        Some(match self {
            Key::LanguageTitle => "നിങ്ങളുടെ ഭാഷ തിരഞ്ഞെടുക്കുക",
            Key::NameTitle => "സെൻവി നിങ്ങളെ എന്ത് വിളിക്കണം?",
            Key::NameHint => "നിങ്ങളുടെ പേര്",
            Key::CountryTitle => "നിങ്ങൾ ഏത് രാജ്യത്താണ്?",
            Key::CurrencyTitle => "നിങ്ങൾ ഏത് കറൻസി ഉപയോഗിക്കുന്നു?",
            Key::ModeTitle => "എങ്ങനെ ഉത്തരം നൽകണം?",
            Key::ModeLocal => "ഈ ഉപകരണത്തിൽ. നിങ്ങൾ അയക്കാതെ ഒന്നും പുറത്തേക്ക് പോകുന്നില്ല.",
            Key::ModeCloud => "നിങ്ങളുടെ സ്വന്തം കീ ഉപയോഗിച്ച് ഒരു സേവനത്തിലൂടെ.",
            Key::CloudNeedsKey => "ഇത് തിരഞ്ഞെടുക്കുന്നതിന് മുൻപ് നിങ്ങളുടെ കീ ചേർക്കുക.",
            Key::ModelTitle => "ഒരു മോഡൽ തിരഞ്ഞെടുക്കുക",
            Key::ModelFits => "ഈ ഉപകരണത്തിൽ ഒതുങ്ങും",
            Key::ModelDoesNotFit => "ഈ ഉപകരണത്തിന് വലുതാണ്",
            Key::ModelUnknown => "ഈ ഉപകരണം മെമ്മറി അറിയിച്ചിട്ടില്ല, അതിനാൽ ഇത് പരിശോധിച്ചിട്ടില്ല",
            Key::DoneTitle => "തയ്യാർ",
            Key::BetaNote => "ഈ ഭാഷ ബീറ്റയിലാണ്: ചില വാക്കുകൾ ഇംഗ്ലീഷിൽ ആയിരിക്കാം.",
            Key::TabHome => "പ്രധാനം",
            Key::TabChat => "സംഭാഷണം",
            Key::TabMemory => "ഓർമ്മ",
            Key::TabTasks => "ജോലികൾ",
            Key::TabYou => "നിങ്ങൾ",
            Key::StateNoModel => "മോഡൽ ഇല്ല",
            Key::StateLocal => "ഈ ഉപകരണത്തിൽ",
            Key::HomeGreeting => "നമസ്കാരം",
            Key::HomePromise => "ഇവിടെ എല്ലാം ഈ ഫോണിൽ ഓടുന്നു. നിങ്ങൾ അയക്കാതെ ഒന്നും പുറത്തേക്ക് പോകുന്നില്ല.",
            Key::HomeAskHint => "എന്തും ചോദിക്കാം",
            Key::HomeNotBuilt => "ഇനിയും ഉണ്ടാക്കിയിട്ടില്ല: ശബ്ദം, പി.ഡി.എഫ് വായന.",
            Key::HomeFooter => "അക്കൗണ്ട് ഇല്ല. ടെലിമെട്രി ഇല്ല. നിങ്ങൾ അയക്കാതെ ഒന്നും ഈ ഫോണിൽ നിന്ന് പുറത്തേക്ക് പോകുന്നില്ല.",
            Key::SettingsEngineToggle => "ലോക്കൽ എൻജിൻ ഉപയോഗിക്കുക (പരീക്ഷണം)",
            Key::SettingsAppearance => "രൂപം",
            Key::SettingsTextSize => "അക്ഷര വലിപ്പം",
            Key::SettingsHighContrast => "ഉയർന്ന കോൺട്രാസ്റ്റ്",
            Key::SettingsDiagnostics => "ഡയഗ്നോസ്റ്റിക്സും അഭ്യർത്ഥന ലോഗും",
            Key::SettingsModels => "മോഡലുകൾ",
            Key::ChatGreeting => "സെൻവി. ഇവിടെ എല്ലാം ഈ ഉപകരണത്തിൽ ഓടുന്നു.",
            Key::ChatAskHint => "സെൻവിയോട് ചോദിക്കുക",
            Key::ChatSend => "അയക്കുക",
            Key::ChatStartup => "തുടക്കം",
            Key::ChatHide => "മറയ്ക്കുക",
            Key::ChatNoLog => "ലോഗ് ഫയൽ തുറക്കാനായില്ല",
            Key::SetupNotBuilt => "ഈ ചോദ്യത്തിന്റെ സ്ക്രീൻ ഇനിയും ഉണ്ടാക്കിയിട്ടില്ല. നിങ്ങൾ നൽകുന്ന ഉത്തരം സൂക്ഷിച്ചുവയ്ക്കുന്നു.",
            Key::SetupOtherLanguages => "മറ്റ് ഭാഷകൾ ഇനിയും നൽകിയിട്ടില്ല: ഈ ബിൽഡിൽ അവയ്ക്ക് വാക്കുകൾ ഇല്ല, അല്ലെങ്കിൽ അവയുടെ ലിപി ശരിയായി വരയ്ക്കാനാകില്ല.",
            Key::SetupContinue => "തുടരുക",
            Key::CountryHint => "രണ്ട് അക്ഷരം, ഉദാ: ഇന്ത്യയ്ക്ക് IN",
            Key::CurrencyHint => "മൂന്ന് അക്ഷരം, ഉദാ: രൂപയ്ക്ക് INR",
            Key::MemoryNotBuilt => "ഓർമ്മ: ഇനിയും ഉണ്ടാക്കിയിട്ടില്ല",
            Key::TasksNotBuilt => "ജോലികൾ: ഇനിയും ഉണ്ടാക്കിയിട്ടില്ല",
            Key::LedgerNotBuilt => "ഗ്രീൻ ലെഡ്ജർ: കണക്ക് പരീക്ഷിച്ചു, സ്ക്രീൻ ഇനിയും ഉണ്ടാക്കിയിട്ടില്ല",
            Key::DiagTitle => "ഡയഗ്നോസ്റ്റിക്സ്",
            Key::DiagCopy => "പകർത്തുക",
            Key::DiagProbe => "എൻജിൻ പരിശോധിക്കുക",
            Key::DiagRequests => "അഭ്യർത്ഥനകൾ:",
            Key::MemoryEmpty => "ഇനിയും ഒന്നും സൂക്ഷിച്ചിട്ടില്ല. ഇവിടെ ചേർക്കുന്നതാണ് അസിസ്റ്റന്റിന് ഓർമ്മിക്കാനാകുന്നത്.",
            Key::MemoryHint => "ഓർമ്മിക്കാനുള്ള ഒരു കാര്യം",
            Key::MemoryAdd => "ചേർക്കുക",
            Key::MemoryDelete => "നീക്കുക",
            Key::TasksEmpty => "പട്ടികയിൽ ഒന്നും ഇല്ല. ആദ്യത്തെ കാര്യം ഇവിടെ ചേർക്കുക.",
            Key::TasksHint => "ചെയ്യാനുള്ള ഒരു കാര്യം",
            Key::TasksAdd => "ചേർക്കുക",
            Key::TasksDone => "കഴിഞ്ഞു",
            Key::TasksReopen => "തിരികെ ചേർക്കുക",
            Key::TasksDelete => "നീക്കുക",
            Key::LedgerNeeds => "ഇതിന് വേണ്ടത്: ഈ ഫോണിൽ ഒരു മോഡലിനെ ഓടിച്ചുള്ള ഒരു ഉത്തരം, താരതമ്യത്തിന് സെർവറിന്റെ വേഗതയും വൈദ്യുതിയും, വെള്ളത്തിന്റെയും ഗ്രിഡിന്റെയും സ്ഥിരാങ്കങ്ങൾ, നിങ്ങളുടെ വൈദ്യുതി നിരക്ക്. ഇവയെല്ലാം ഉണ്ടാകുന്നതുവരെ ഓരോ വരിയും unknown എന്നും കാരണവും പറയും.",
            Key::LedgerProvenance => "ഉറവിടം:",
            Key::DataTitle => "നിങ്ങളുടെ ഡാറ്റ",
            Key::DataCounts => "ഓർമ്മകൾ: {}   ജോലികൾ: {}   ലെഡ്ജർ കണക്കുകൾ: {}",
            Key::DataDelete => "എല്ലാം നീക്കുക",
            Key::DataConfirm => "എല്ലാം നീക്കാൻ വീണ്ടും തൊടുക. ഇത് തിരികെ കൊണ്ടുവരാനാകില്ല.",
            Key::DataDeleted => "നീക്കി.",
            Key::DataExport => "വെറും ടെക്സ്റ്റായി പുറത്തെടുക്കുക",
            Key::DataExportWarning => "പുറത്തെടുക്കുന്ന ഫയൽ എൻക്രിപ്റ്റ് ചെയ്തിട്ടില്ല. ആ ഫയൽ വായിക്കാൻ കഴിയുന്ന ആർക്കും അതിലുള്ളതെല്ലാം വായിക്കാം.",
            Key::DataExported => "{} എന്ന ഫയലിലേക്ക് പുറത്തെടുത്തു",
            Key::StageLoading => "എൻജിനും മോഡലും തുറക്കുന്നു. ഫോണിൽ ഇതിന് ഒരു മിനിറ്റ് വരെ എടുത്തേക്കാം.",
            Key::StageAsking => "മോഡലിനോട് ചോദിക്കുന്നു.",
            Key::ModelTooBig => "ഈ മോഡലിന് {} വലിപ്പമുണ്ട്, ഫോണിൽ ഒഴിവുള്ള മെമ്മറിയിൽ അത് ഒതുങ്ങുന്നില്ല. ചെറിയൊരു മോഡൽ തിരഞ്ഞെടുക്കുക.",
            Key::ModelOutOfMemory => "ഈ മോഡൽ തുറക്കുമ്പോൾ ഫോണിന്റെ മെമ്മറി തികഞ്ഞില്ല. ചെറിയൊരു മോഡൽ തിരഞ്ഞെടുത്ത് വീണ്ടും ശ്രമിക്കുക.",
            Key::FirstWords => "ആദ്യ വാക്കുകൾ {} മില്ലിസെക്കൻഡിൽ.",
            Key::SpeedLocal => "സെക്കൻഡിൽ {} കഷണങ്ങൾ, ഈ ഉപകരണത്തിൽ.",
        })
    }

    /// The text for a language tag, falling back to English when that language
    /// has no entry. The fallback is deliberate: a person reading a beta
    /// language sees English rather than an empty line or a key name.
    pub fn text(self, language: &str) -> &'static str {
        match primary(language) {
            "ml" => self.malayalam().unwrap_or_else(|| self.english()),
            _ => self.english(),
        }
    }

    /// Whether this language has its own words for this key.
    pub fn is_translated(self, language: &str) -> bool {
        match primary(language) {
            "ml" => self.malayalam().is_some(),
            "en" => true,
            _ => false,
        }
    }
}

/// The title to show for a first-run step, so a screen asks the strings for it
/// rather than keeping its own copy of the order.
pub fn title_for(step: crate::onboarding::Step) -> Key {
    use crate::onboarding::Step;
    match step {
        Step::Language => Key::LanguageTitle,
        Step::Name => Key::NameTitle,
        Step::Country => Key::CountryTitle,
        Step::Currency => Key::CurrencyTitle,
        Step::Mode => Key::ModeTitle,
        Step::Model => Key::ModelTitle,
        Step::Done => Key::DoneTitle,
    }
}

fn primary(tag: &str) -> &str {
    tag.split(['-', '_']).next().unwrap_or(tag)
}

/// How much of a language is written, so the interface can be honest about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coverage {
    pub translated: usize,
    pub total: usize,
}

impl Coverage {
    pub fn complete(&self) -> bool {
        self.translated == self.total
    }

    /// The share written, 0 to 100, for a line the person can read.
    pub fn percent(&self) -> usize {
        if self.total == 0 {
            return 0;
        }
        self.translated * 100 / self.total
    }
}

/// What a language has, checked against the catalogue rather than assumed.
pub fn coverage(language: &str) -> Coverage {
    Coverage {
        translated: ALL.iter().filter(|k| k.is_translated(language)).count(),
        total: ALL.len(),
    }
}

/// True when this build claims to have this language's own words and does not.
/// The interface uses it to keep the Beta label honest.
pub fn claims_more_than_it_has(language: &str) -> bool {
    match i18n::by_code(language) {
        Some(l) => l.status == i18n::Status::Tested && !coverage(language).complete(),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_english_and_no_key_is_empty() {
        for key in ALL {
            assert!(!key.english().trim().is_empty(), "{} has no English text", key.code());
            assert!(!key.code().trim().is_empty());
        }
    }

    #[test]
    fn every_key_has_malayalam() {
        // Malayalam is the one language written by hand here. If a key is added
        // without it, this fails rather than leaving a line in English on a
        // screen he reads in Malayalam.
        for key in ALL {
            assert!(key.malayalam().is_some(), "{} has no Malayalam", key.code());
            assert!(!key.malayalam().unwrap().trim().is_empty(), "{} has empty Malayalam", key.code());
        }
    }

    #[test]
    fn the_chat_speed_lines_are_written_in_malayalam_not_english() {
        // These two lines are built from a number and a pattern. They were
        // format strings written in the interface, which is why they stayed
        // English on a Malayalam screen.
        for key in [Key::FirstWords, Key::SpeedLocal] {
            let malayalam = key.malayalam().expect("Malayalam text");
            assert!(malayalam.contains("{}"), "{} has no place for the number", key.code());
            let latin: String = malayalam.chars().filter(|c| c.is_ascii_alphabetic()).collect();
            assert!(latin.is_empty(), "{} still has English in Malayalam: {latin}", key.code());
        }
    }

    #[test]
    fn a_language_with_no_words_falls_back_to_english_rather_than_a_key_name() {
        for key in ALL {
            assert_eq!(key.text("de"), key.english(), "{} should fall back for German", key.code());
            assert_eq!(key.text("ml-IN"), key.malayalam().unwrap(), "a region subtag still finds Malayalam");
            assert!(!key.text("de").contains("first_run."), "a key name must never be shown");
        }
    }

    #[test]
    fn every_first_run_step_has_a_title_and_none_repeats_another() {
        use crate::onboarding::Step;
        let steps = [Step::Language, Step::Name, Step::Country, Step::Currency, Step::Mode, Step::Model, Step::Done];
        let mut seen = Vec::new();
        for step in steps {
            let key = title_for(step);
            assert!(!key.english().trim().is_empty(), "{} has no title", step.key());
            assert!(!seen.contains(&key), "two steps share the title {}", key.code());
            seen.push(key);
        }
        assert_eq!(title_for(Step::Done), Key::DoneTitle);
    }

    #[test]
    fn coverage_says_what_is_really_written() {
        assert!(coverage("ml").complete());
        assert_eq!(coverage("ml").percent(), 100);
        assert_eq!(coverage("de").translated, 0);
        assert_eq!(coverage("de").percent(), 0);
        assert_eq!(coverage("de").total, ALL.len());
    }

    #[test]
    fn a_tested_language_that_is_not_finished_is_flagged() {
        // English is Tested and complete; Malayalam is Beta and complete.
        assert!(!claims_more_than_it_has("en"));
        assert!(!claims_more_than_it_has("ml"));
        // A language this build does not list is not a claim it can break.
        assert!(!claims_more_than_it_has("xx"));
    }
}
