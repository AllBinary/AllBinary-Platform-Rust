//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.game.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Enumeration;
use super::*;
// use crate::java::util::Enumeration::Enumeration;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::javax::microedition::lcdui::Command::Command;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::javax::microedition::lcdui::Displayable::Displayable;
use crate::javax::microedition::lcdui::NullCanvas::NullCanvas;
use crate::javax::microedition::midlet::MIDletStateChangeException::MIDletStateChangeException;
use crate::org::allbinary::J2MEUtil::J2MEUtil;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::business::advertisement::GameAdStateFactory::GameAdStateFactory;
use crate::org::allbinary::canvas::FullScreenUtil::FullScreenUtil;
use crate::org::allbinary::canvas::GameStatisticsFactory::GameStatisticsFactory;
use crate::org::allbinary::debug::DebugFactory::DebugFactory;
use crate::org::allbinary::debug::DebugInterface::DebugInterface;
use crate::org::allbinary::game::GameAdState::GameAdState;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::game::GameMode::GameMode;
use crate::org::allbinary::game::GameStrings::GameStrings;
use crate::org::allbinary::game::GameTypeFactory::GameTypeFactory;
use crate::org::allbinary::game::PlayerTypesFactory::PlayerTypesFactory;
use crate::org::allbinary::game::commands::GameCommandsFactory::GameCommandsFactory;
use crate::org::allbinary::game::configuration::GameOptionsForm::GameOptionsForm;
use crate::org::allbinary::game::configuration::GameOptionsFormFactory::GameOptionsFormFactory;
use crate::org::allbinary::game::configuration::InGameFeatures::InGameFeatures;
use crate::org::allbinary::game::configuration::InGameOptionsForm::InGameOptionsForm;
use crate::org::allbinary::game::configuration::InGameOptionsFormFactory::InGameOptionsFormFactory;
use crate::org::allbinary::game::configuration::LoadGameForm::LoadGameForm;
use crate::org::allbinary::game::configuration::event::ChangedGameFeatureListener::ChangedGameFeatureListener;
use crate::org::allbinary::game::configuration::event::GameFeatureEventHandler::GameFeatureEventHandler;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureFormUtil::GameFeatureFormUtil;
use crate::org::allbinary::game::configuration::feature::MainFeatureFactory::MainFeatureFactory;
use crate::org::allbinary::game::configuration::persistance::GamePersistanceSingleton::GamePersistanceSingleton;
use crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistance;
use crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas;
use crate::org::allbinary::game::displayable::canvas::BasicPaintablesCanvas::BasicPaintablesCanvas;
use crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvas;
use crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface;
use crate::org::allbinary::game::displayable::canvas::GameEventHandlerUtil::GameEventHandlerUtil;
use crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas;
use crate::org::allbinary::game::displayable::canvas::GameInputMappingInstructionsCanvas::GameInputMappingInstructionsCanvas;
use crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener;
use crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable;
use crate::org::allbinary::game::input::TextNotificationUtil::TextNotificationUtil;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEventHandler::GameNotificationEventHandler;
use crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintable;
use crate::org::allbinary::game::score::HighScoreCommands::HighScoreCommands;
use crate::org::allbinary::game::score::HighScoreCommandsFactory::HighScoreCommandsFactory;
use crate::org::allbinary::game::score::displayable::HighScoreTextBox::HighScoreTextBox;
use crate::org::allbinary::game::score::displayable::HighScoreUtil::HighScoreUtil;
use crate::org::allbinary::game::score::displayable::HighScoresCanvas::HighScoresCanvas;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;
use crate::org::allbinary::graphics::ResizableListenerHandler::ResizableListenerHandler;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::color::ColorChangeEventHandler::ColorChangeEventHandler;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas;
use crate::org::allbinary::graphics::displayable::command::MyCommandsFactory::MyCommandsFactory;
use crate::org::allbinary::graphics::displayable::screen::AboutCommandProcessor::AboutCommandProcessor;
use crate::org::allbinary::graphics::displayable::screen::AboutPaintableFactory::AboutPaintableFactory;
use crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm;
use crate::org::allbinary::graphics::displayable::screen::WebCommandProcessor::WebCommandProcessor;
use crate::org::allbinary::input::AllBinarySensorManager::AllBinarySensorManager;
use crate::org::allbinary::input::event::VirtualKeyboardEventHandler::VirtualKeyboardEventHandler;
use crate::org::allbinary::input::motion::gesture::observer::BasicMotionGesturesHandler::BasicMotionGesturesHandler;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactory;
use crate::org::allbinary::logic::system::security::licensing::InApplicationPurchaseFactory::InApplicationPurchaseFactory;
use crate::org::allbinary::logic::system::security::licensing::LockableFeature::LockableFeature;
use crate::org::allbinary::logic::system::security::licensing::LockableFeatureFactory::LockableFeatureFactory;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::media::audio::AllBinaryMediaManager::AllBinaryMediaManager;
use crate::org::allbinary::midlet::MidletStrings::MidletStrings;
use crate::org::allbinary::midlet::ProgressMidlet::ProgressMidlet;
use crate::org::allbinary::thread::NullThread::NullThread;
use crate::org::allbinary::thread::ThreadFactoryUtil::ThreadFactoryUtil;
use crate::org::allbinary::thread::ThreadUtil::ThreadUtil;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::EnumerationUtil::EnumerationUtil;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use super::GameMidletStateFactory::GameMidletStateFactory;
use super::DemoGameMidletEvent::DemoGameMidletEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameMidlet {
    pub base: ProgressMidlet,
    pub enumerationUtil: Option<Rc<RefCell<EnumerationUtil>>>,
    pub basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>>,
    pub features: Option<Rc<RefCell<Features>>>,
    pub midletStrings: Option<Rc<RefCell<MidletStrings>>>,
    pub myCommandsFactory: Option<Rc<RefCell<MyCommandsFactory>>>,
    pub gameStrings: Option<Rc<RefCell<GameStrings>>>,
    pub gameAdStateFactory: Option<Rc<RefCell<GameAdStateFactory>>>,
    pub gameStateFactory: Option<Rc<RefCell<GameStateFactory>>>,
    pub tsUtil: Option<Rc<RefCell<TsUtil>>>,
    pub DISPLAYABLE: String,
    pub COMMAND_NAME: String,
    pub NO_COMMAND: String,
    pub NO_DISPLAYABLE: String,
    pub COMMAND_ACTION: String,
    pub PAUSE_APP_BACKGROUND: String,
    pub UN_PAUSE_APP_BACKGROUND: String,
    pub aboutCommandProcessor: Option<Rc<RefCell<AboutCommandProcessor>>>,
    pub webCommandProcessor: Option<Rc<RefCell<WebCommandProcessor>>>,
    pub gameMidletStateFactory: Option<Rc<RefCell<GameMidletStateFactory>>>,
    pub gameStartTimeHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub fullScreenUtil: Option<Rc<RefCell<FullScreenUtil>>>,
    pub debugInterface: Option<Rc<RefCell<dyn DebugInterface>>>,
    pub allbinaryGameCanvasRunnableInterface: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>>,
    pub thread: Option<Rc<RefCell<Thread>>>,
    pub loadGameForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>>,
    pub isFullScreen: bool,
    pub resized: bool,
    pub startedBefore: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameMidlet
impl crate::java::lang::JavaCycles::JavaTrace for GameMidlet {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.enumerationUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.features, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.midletStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myCommandsFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameAdStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.tsUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.aboutCommandProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.webCommandProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameMidletStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStartTimeHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.fullScreenUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.debugInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allbinaryGameCanvasRunnableInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.thread, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.loadGameForm, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.enumerationUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.features);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.midletStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myCommandsFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameAdStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.tsUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.aboutCommandProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.webCommandProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameMidletStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStartTimeHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.fullScreenUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.debugInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allbinaryGameCanvasRunnableInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.thread);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.loadGameForm);
    }
}

impl CommandListener for GameMidlet {
    fn commandAction(&mut self, mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut displayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) { Self::commandAction(self, command, displayable) }
}

impl GameMidlet {
    

    pub fn new_struct(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(clientInformationFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(clientInformationFactory.clone());
        this.enumerationUtil = EnumerationUtil::getInstance();
        this.basicColorFactory = BasicColorFactory::getInstance();
        this.features = Features::getInstance();
        this.midletStrings = MidletStrings::getInstance();
        this.myCommandsFactory = MyCommandsFactory::getInstance();
        this.gameStrings = GameStrings::getInstance();
        this.gameAdStateFactory = GameAdStateFactory::getInstance();
        this.gameStateFactory = GameStateFactory::getInstance();
        this.tsUtil = TsUtil::getInstance();
        this.DISPLAYABLE = String::from(" Displayable: ");
        this.COMMAND_NAME = String::from("command Name/Label: ");
        this.NO_COMMAND = String::from("No Command");
        this.NO_DISPLAYABLE = String::from("No Displayable");
        this.COMMAND_ACTION = jcall!(StringMaker::new()).append(String::from("GameMidlet::")).append(({ let java_field = jcall!(this.midletStrings).COMMAND_ACTION.clone(); java_field }).clone()).toString();
        this.PAUSE_APP_BACKGROUND = String::from("pauseAppBackground");
        this.UN_PAUSE_APP_BACKGROUND = String::from("unPauseAppBackground");
        this.aboutCommandProcessor = AboutCommandProcessor::getInstance();
        this.webCommandProcessor = WebCommandProcessor::getInstance();
        this.gameMidletStateFactory = GameMidletStateFactory::getInstance();
        this.gameStartTimeHelper = TimeDelayHelper::new(240).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.fullScreenUtil = FullScreenUtil::getInstance();
        this.allbinaryGameCanvasRunnableInterface = crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn GameCanvasRunnableInterface>>);
        this.thread = crate::org::allbinary::thread::NullThread::NullThread_NULL_THREAD.with(Clone::clone).clone();
        this.startedBefore = false;
        // super(...) is in the struct literal above
        jcall!(SmallIntegerSingletonFactory::getInstance()).initWithRange(0x291, 6);
        this.loadGameForm = { let java_value = (CommandForm::getNullCommandForm()).clone(); java_value };
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        jcall!(progressCanvas).init(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
        jcall!(GameFeatureEventHandler::getInstance()).addListenerInterface({ let java_argument = ChangedGameFeatureListener::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>); java_argument });
        jcall!(GamePersistanceSingleton::getInstance()).clear();
        this.debugInterface = { let java_value = (DebugFactory::getInstance()).clone(); java_value };
        { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::init(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
    }

    pub fn new(mut clientInformationFactory: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::ClientInformationFactory::ClientInformationFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(clientInformationFactory);
        this
    }
    

    pub fn init(&mut self) {
    }
    

    // throws Exception
    pub fn setDemo(&mut self) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn createGame(&mut self) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn mediaShutdown(&mut self) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    pub fn stopAll(&mut self) {
    }
    

    pub fn pauseApp(&mut self) {
        { let java_arguments = (true,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
        jcall!({ let receiver = jcall!(gameAdState).getAdvertisements(); receiver }).stopAll();
    }
    

    pub fn pauseAppBackground(&mut self, mut background: bool) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PAUSE_APP_BACKGROUND.clone());
        if !match (&self.allbinaryGameCanvasRunnableInterface, &crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.allbinaryGameCanvasRunnableInterface).pause();
        } else {
            jcall!(self.logUtil).putF(String::from("<<<<<< Null"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.PAUSE_APP_BACKGROUND.clone());
        }
        jcall!(AllBinarySensorManager::getInstance()).shutdown();
    }
    

    pub fn unPauseApp(&mut self) {
        { let java_arguments = (true,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::unPauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
        jcall!({ let receiver = jcall!(gameAdState).getAdvertisements(); receiver }).startAll();
    }
    

    pub fn unPauseAppBackground(&mut self, mut background: bool) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.UN_PAUSE_APP_BACKGROUND.clone());
        jcall!(AllBinarySensorManager::getInstance()).init();
        let mut gameCanvasRunnableInterface: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> = self.allbinaryGameCanvasRunnableInterface.clone();
        if !match (&gameCanvasRunnableInterface, &crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(gameCanvasRunnableInterface).unPause();
        } else {
            jcall!(self.logUtil).putF(String::from("<<<<<< Null"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.UN_PAUSE_APP_BACKGROUND.clone());
        }
    }
    

    pub fn destroyAppInRunnable(&mut self, mut unconditional: bool, mut isProgress: bool) {
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        if isProgress {
            jcall!(progressCanvas).start();
            { let java_arguments = (({ let java_field = jcall!(self.myCommandsFactory).SET_DISPLAYABLE.clone(); java_field }).clone(), progressCanvas.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>),); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
        }
        { let java_arguments = (unconditional.clone(),); crate::javax::microedition::midlet::MIDlet::MIDletDyn::destroyApp(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        if isProgress {
            crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endOnReference((progressCanvas).clone());
        }
    }
    

    pub fn destroyApp(&mut self, mut unconditional: bool) {
        let mut METHOD_NAME: String = String::from("GameMidlet::destroyApp");
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            PreLogUtil::put({ let java_argument = jcall!(GameStatisticsFactory::getInstance()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
            let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
            jcall!({ let receiver = jcall!(gameAdState).getAdvertisements(); receiver }).stopAll();
            if !{ let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::isDestroyed(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::stopGameCanvasRunnableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                { let java_arguments = (crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn GameCanvasRunnableInterface>>),); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::setGameCanvasRunnableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::mediaShutdown(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            } else {
                jcall!(self.logUtil).putF(String::from("Midlet Managment Error: Midlet Should Only Be Destroyed Once"), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
            }
            self.base.destroyApp(true);
            PreLogUtil::put(({ let java_field = jcall!(self.commonStrings).END.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(), crate::java_into_object(e.clone()));
            }
        }
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).END.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
    }
    

    // throws MIDletStateChangeException
    pub fn startApp(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
            jcall!({ let receiver = jcall!(gameAdState).getAdvertisements(); receiver }).startAll();
            let mut START_APP: String = String::from("startApp");
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), START_APP.clone());
            let mut gameCanvasRunnableInterface: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> = self.allbinaryGameCanvasRunnableInterface.clone();
            if match (&gameCanvasRunnableInterface, &crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(self.gameMidletStateFactory).setCurrentGameState(({ let java_field = jcall!(self.gameStateFactory).NO_GAME_STATE.clone(); java_field }).clone());
                { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::setDemo(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            } else {
                jcall!(self.logUtil).putF(String::from("GameCanvasRunnableInterface is available"), crate::java_into_object(String::from(std::any::type_name::<Self>())), START_APP.clone());
                if match (&gameCanvasRunnableInterface, &{ let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getCurrentDisplayable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::unPauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                } else {
                    jcall!(self.logUtil).putF(String::from("GameCanvasRunnableInterface is not current displayable"), crate::java_into_object(String::from(std::any::type_name::<Self>())), START_APP.clone());
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("startApp"), crate::java_into_object(e.clone()));
            { let java_arguments = (false,); crate::javax::microedition::midlet::MIDlet::MIDletDyn::destroyApp(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_arguments = (); crate::javax::microedition::midlet::MIDlet::MIDletDyn::notifyDestroyed(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            }
        }
    }
    

    // synchronized
    pub fn commandAction(&mut self, mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut displayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut displayableAsString: String = self.NO_DISPLAYABLE.clone();
            if !crate::java::lang::JavaSelf::java_is_null(&(displayable)) {
                displayableAsString = { let java_value = (jcall!(displayable).as_Displayable_mut().toString()).clone(); java_value };
            }
            let mut label: String = self.NO_COMMAND.clone();
            if !crate::java::lang::JavaSelf::java_is_null(&(command)) {
                label = { let java_value = (jcall!(command).getLabel()).clone(); java_value };
            }
            PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(self.COMMAND_NAME.clone()).append(label.clone()).append(self.DISPLAYABLE.clone()).append(displayableAsString.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.COMMAND_ACTION.clone());
            let mut gameCommandsFactory: Option<Rc<RefCell<GameCommandsFactory>>> = GameCommandsFactory::getInstance();
            let mut allbinaryGameCanvasRunnableInterface: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> = self.allbinaryGameCanvasRunnableInterface.clone();
            let mut gameCanvasRunnableInterface: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = crate::java::lang::JavaSelf::java_box_reference(allbinaryGameCanvasRunnableInterface.clone());
            if match (&command, &({ let java_field = jcall!(gameCommandsFactory).SHOW_GAME_CANVAS.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                if ({ let java_value = !crate::java::lang::JavaSelf::java_erased_reference_equals(&(gameCanvasRunnableInterface), &(({ let java_value = jcall!({ let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getCurrent(); java_value }))); java_value }) && ({ let java_value = jcall!(allbinaryGameCanvasRunnableInterface).getType(); java_value }) != jcall!(crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone)).getType() {
                    { let java_arguments = ({ let erased = (gameCanvasRunnableInterface).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::javax::microedition::lcdui::Displayable::Displayable>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>) }) },); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::setDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                }
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::unPauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).CLOSE_AND_SHOW_GAME_CANVAS.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut menuListener: Option<Rc<RefCell<dyn MenuListener>>> = { let reference = (displayable).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn MenuListener, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
                jcall!(menuListener).close();
                { let java_arguments = ({ let erased = (gameCanvasRunnableInterface).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::javax::microedition::lcdui::Displayable::Displayable>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>) }) },); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::setDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::unPauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).EXIT_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                if jcall!({ let receiver = jcall!(GameMidletEventHandler::GameMidletEventHandler::getInstance()).getEventListenerInterfaceListP(); receiver }).size() == 0 {
                    { let java_arguments = (true,); crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn::exitProgress(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                }
                jcall!(GameMidletEventHandler::GameMidletEventHandler::getInstance()).fireEvent(DemoGameMidletEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))), { let java_argument = ({ let java_field = jcall!(DemoGameMidletStateFactory::DemoGameMidletStateFactory::getInstance()).NONE.clone(); java_field }).clone(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).EXIT_WITHOUT_PROGRESS_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn::exitProgress(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).START_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&command, &({ let java_field = jcall!(gameCommandsFactory).RESTART_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&command, &({ let java_field = jcall!(gameCommandsFactory).CONTINUE_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                if !match (&jcall!(self.gameMidletStateFactory).getCurrentGameState(), &({ let java_field = jcall!(self.gameStateFactory).PLAYING_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&command, &({ let java_field = jcall!(gameCommandsFactory).RESTART_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    if jcall!(self.gameStartTimeHelper).isTimeTNT() {
                        if match (&command, &({ let java_field = jcall!(gameCommandsFactory).START_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::isDemoLoading(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                            jcall!(self.logUtil).putF(String::from("Trying to Start Game Before Loading Complete"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.midletStrings).COMMAND_ACTION.clone(); java_field }).clone());
                        } else {
                            self.startedBefore = true;
                            { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                            jcall!(self.gameMidletStateFactory).setCurrentGameState(({ let java_field = jcall!(self.gameStateFactory).PLAYING_GAME_STATE.clone(); java_field }).clone());
                        }
                    } else {
                        jcall!(self.logUtil).putF(String::from("Starting Game Too Often"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.midletStrings).COMMAND_ACTION.clone(); java_field }).clone());
                    }
                } else {
                    jcall!(self.logUtil).putF(String::from("Already in playing state"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.COMMAND_ACTION.clone());
                }
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).BUY_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut inApplicationPurchaseFactory: Option<Rc<RefCell<InApplicationPurchaseFactory>>> = InApplicationPurchaseFactory::getInstance();
                let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(LockableFeatureFactory::getInstance()).getList();
                let mut lockableFeature: Option<Rc<RefCell<LockableFeature>>> = { let java_object = (jcall!(list).get(0)).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<LockableFeature>>>>().expect("ClassCastException").clone() }) };
                if ({ let java_value = jcall!(list).size() > 0; java_value }) && !jcall!(inApplicationPurchaseFactory).isPurchased(lockableFeature.clone()) {
                    jcall!(inApplicationPurchaseFactory).purchase(lockableFeature.clone());
                } else {
                    jcall!(TextNotificationUtil::getInstance()).fireSuccess(String::from("Already Purchased"));
                }
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).QUIT_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                if jcall!(self.gameStartTimeHelper).isTimeTNT() {
                    if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::score::displayable::HighScoreTextBox::HighScoreTextBox, _>(&(displayable)).is_some() {
                        let mut menuListener: Option<Rc<RefCell<dyn MenuListener>>> = { let reference = (displayable).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn MenuListener, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
                        jcall!(menuListener).close();
                    }
                    { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::stopGameCanvasRunnableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                    jcall!(self.gameMidletStateFactory).setCurrentGameState(({ let java_field = jcall!(self.gameStateFactory).NO_GAME_STATE.clone(); java_field }).clone());
                    { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::setDemo(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                }
            } else if match (&command, &({ let java_field = jcall!(self.myCommandsFactory).RESUME_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::unPauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &({ let java_field = jcall!(self.myCommandsFactory).PAUSE_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &({ let java_field = jcall!(self.myCommandsFactory).SET_DISPLAYABLE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                { let java_arguments = (displayable.clone(),); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::setDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                let mut menuListener: Option<Rc<RefCell<dyn MenuListener>>> = { let reference = (displayable).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn MenuListener, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
                jcall!(menuListener).open();
                { let java_arguments = (displayable.clone(),); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::setDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).START_TRACE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(self.debugInterface).start();
                let mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> = (allbinaryGameCanvasRunnableInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                jcall!(gameCanvas).as_AllBinaryGameCanvas_mut().addCommand(({ let java_field = jcall!(gameCommandsFactory).STOP_TRACE.clone(); java_field }).clone());
                jcall!(gameCanvas).as_AllBinaryGameCanvas_mut().removeCommand(({ let java_field = jcall!(gameCommandsFactory).START_TRACE.clone(); java_field }).clone());
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).STOP_TRACE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                jcall!(self.debugInterface).stop();
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::unPauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                let mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> = (allbinaryGameCanvasRunnableInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                jcall!(gameCanvas).as_AllBinaryGameCanvas_mut().addCommand(({ let java_field = jcall!(gameCommandsFactory).START_TRACE.clone(); java_field }).clone());
                jcall!(gameCanvas).as_AllBinaryGameCanvas_mut().removeCommand(({ let java_field = jcall!(gameCommandsFactory).STOP_TRACE.clone(); java_field }).clone());
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).DEFAULT_OPTIONS.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut tempDisplayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> = displayable.clone();
                if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::configuration::GameOptionsForm::GameOptionsForm, _>(&(tempDisplayable)).is_some() {
                    jcall!(GameFeatureFormUtil::getInstance()).setDefault((tempDisplayable).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
                }
            } else if match (&command, &crate::org::allbinary::game::displayable::canvas::GameInputMappingInstructionsCanvas::GameInputMappingInstructionsCanvas_DISPLAY.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut tempDisplayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> = displayable.clone();
                if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas, _>(&(tempDisplayable)).is_some() {
                    let mut gameInputMappingCanvas: Option<Rc<RefCell<GameInputMappingCanvas>>> = (tempDisplayable).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<GameInputMappingCanvas>() }, "ClassCastException: not a GameInputMappingCanvas"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<GameInputMappingCanvas>) } });
                    jcall!(gameInputMappingCanvas).update();
                }
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getInputMappingInstructionsCanvas(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>); java_argument },); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if jcall!(HighScoreCommandsFactory::getInstance()).isHighScoreCommand(command.clone()) {
                let mut tempDisplayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> = displayable.clone();
                if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::score::displayable::HighScoresCanvas::HighScoresCanvas, _>(&(tempDisplayable)).is_some() {
                    let mut highScoresCanvas: Option<Rc<RefCell<HighScoresCanvas>>> = (tempDisplayable).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<HighScoresCanvas>() }, "ClassCastException: not a HighScoresCanvas"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<HighScoresCanvas>) } });
                    jcall!(highScoresCanvas).updateCommand(command.clone());
                }
            } else if match (&command, &({ let java_field = jcall!(HighScoreCommands::getInstance()).DISPLAY.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createHighScoresCanvas(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>),); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if match (&command, &crate::org::allbinary::game::displayable::canvas::GameInputMappingInstructionsCanvas::GameInputMappingInstructionsCanvas_CLOSE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut menuListener: Option<Rc<RefCell<dyn MenuListener>>> = { let reference = (displayable).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn MenuListener, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
                jcall!(menuListener).close();
                { let java_arguments = (crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas_DISPLAY.with(Clone::clone).clone(), crate::javax::microedition::lcdui::NullCanvas::NullCanvas_NULL_CANVAS.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>),); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if match (&command, &crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas_DISPLAY.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                if J2MEUtil::isHTML() {
                    { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                }
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getInputMappingCanvas(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>); java_argument },); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if match (&command, &crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas_DEFAULT.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut tempDisplayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> = displayable.clone();
                if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas, _>(&(tempDisplayable)).is_some() {
                    let mut gameInputMappingCanvas: Option<Rc<RefCell<GameInputMappingCanvas>>> = (tempDisplayable).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<GameInputMappingCanvas>() }, "ClassCastException: not a GameInputMappingCanvas"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<GameInputMappingCanvas>) } });
                    jcall!(gameInputMappingCanvas).setDefault();
                }
            } else if match (&command, &crate::org::allbinary::game::configuration::InGameOptionsForm::InGameOptionsForm_DISPLAY.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
                jcall!(progressCanvas).addNormalPortion(50, String::from("In Game Options"));
                let mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGameLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                let mut inGameOptionsFormFactory: Option<Rc<RefCell<InGameOptionsFormFactory>>> = InGameOptionsFormFactory::getInstance();
                jcall!(inGameOptionsFormFactory).init(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), InGameFeatures::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::init::Init::InitDyn>>), String::from("Options In Game"), { let java_argument = jcall!(layerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(layerManager).getForegroundBasicColor(); java_argument });
                let mut inGameOptionsForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>> = jcall!(inGameOptionsFormFactory).get();
                jcall!(inGameOptionsForm).setItemStateListener(allbinaryGameCanvasRunnableInterface.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener>>));
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), inGameOptionsForm.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>),); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if match (&command, &crate::org::allbinary::game::configuration::InGameOptionsForm::InGameOptionsForm_DEFAULT.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut inGameOptionsForm: Option<Rc<RefCell<InGameOptionsForm>>> = (jcall!(InGameOptionsFormFactory::getInstance()).get()).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<InGameOptionsForm>() }, "ClassCastException: not a InGameOptionsForm"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<InGameOptionsForm>) } });
                jcall!(GameFeatureFormUtil::getInstance()).setDefault(inGameOptionsForm.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>));
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).DISPLAY_OPTIONS.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                AllBinaryMediaManager::setMuted(true);
                { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::stopAll(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                let mut mainFeatureFactory: Option<Rc<RefCell<MainFeatureFactory>>> = MainFeatureFactory::getInstance();
                self.isFullScreen = { let java_value = (jcall!(self.features).isFeature(({ let java_field = jcall!(mainFeatureFactory).FULL_SCREEN.clone(); java_field }).clone())).clone(); java_value };
                jcall!(ResizableListenerHandler::getInstance()).fireEvent(true);
                { let java_arguments = (false,); crate::javax::microedition::midlet::MIDlet::MIDletDyn::setResized(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getGameOptionsForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>); java_argument },); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).CLOSE_OPTIONS.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(ResizableListenerHandler::getInstance()).fireEvent(false);
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).CLOSE_AND_SHOW_GAME_CANVAS.clone(); java_field }).clone(), displayable.clone(),); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
                let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
                jcall!(stringBuffer).append(String::from("Close isFullScreen/change: "));
                jcall!(stringBuffer).appendboolean(self.isFullScreen.clone());
                jcall!(stringBuffer).appendboolean(jcall!(self.fullScreenUtil).isScreenChange(self.isFullScreen.clone()));
                jcall!(stringBuffer).append(String::from(" isResized: "));
                jcall!(stringBuffer).appendboolean({ let java_arguments = (); crate::javax::microedition::midlet::MIDlet::MIDletDyn::isResized(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) });
                PreLogUtil::put(jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.COMMAND_ACTION.clone());
                if ({ let java_value = { let java_arguments = (); crate::javax::microedition::midlet::MIDlet::MIDletDyn::isResized(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) || ({ let java_value = jcall!(self.fullScreenUtil).isScreenChange(self.isFullScreen.clone()); java_value }) {
                    { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::updateFullScreen(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                }
                AllBinaryMediaManager::setMuted(false);
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).DISPLAY_LOAD_FORM.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                let mut keyValuePersistance: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>> = GamePersistanceSingleton::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>);
                jcall!(keyValuePersistance).clear();
                jcall!(keyValuePersistance).loadAll(self.abeClientInformation.clone());
                if match (&{ let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &({ let java_value = CommandForm::getNullCommandForm(); java_value })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    let mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGameLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                    { let java_arguments = (LoadGameForm::new(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), String::from("Load Game"), { let java_argument = jcall!(layerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(layerManager).getForegroundBasicColor(); java_argument }),); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::setLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                } else {
                    jcall!({ let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).update();
                }
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>); java_argument },); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).LOAD_FILE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut loadGameForm: Option<Rc<RefCell<LoadGameForm>>> = ({ let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<LoadGameForm>() }, "ClassCastException: not a LoadGameForm"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<LoadGameForm>) } });
                let mut index: i32 = jcall!(loadGameForm).getSelectedId();
                if index != -1 {
                    let mut keyValuePersistance: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>> = GamePersistanceSingleton::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>);
                    { let java_arguments = ({ let java_argument = jcall!(keyValuePersistance).get(index.clone()); java_argument },); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::setStartStateHashtable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                    let mut menuListener: Option<Rc<RefCell<dyn MenuListener>>> = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|_java_reference| -> Rc<RefCell<dyn MenuListener>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") });
                    jcall!(menuListener).close();
                    PreLogUtil::put({ let java_argument = jcall!(BasicMotionGesturesHandler::getInstance()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.COMMAND_ACTION.clone());
                    { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).START_COMMAND.clone(); java_field }).clone(), crate::javax::microedition::lcdui::NullCanvas::NullCanvas_NULL_CANVAS.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>),); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
                    PreLogUtil::put({ let java_argument = jcall!(BasicMotionGesturesHandler::getInstance()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.COMMAND_ACTION.clone());
                }
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).DELETE_FILE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut loadGameForm: Option<Rc<RefCell<LoadGameForm>>> = ({ let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<LoadGameForm>() }, "ClassCastException: not a LoadGameForm"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<LoadGameForm>) } });
                let mut index: i32 = jcall!(loadGameForm).getSelectedText();
                if index != -1 {
                    let mut keyValuePersistance: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>> = GamePersistanceSingleton::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>);
                    jcall!(keyValuePersistance).delete(self.abeClientInformation.clone(), index.clone());
                    jcall!(keyValuePersistance).clear();
                    jcall!(keyValuePersistance).loadAllSize(self.abeClientInformation.clone(), 1);
                    jcall!({ let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getLoadGameForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).update();
                }
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).SAVE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut keyValuePersistance: Option<Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>> = GamePersistanceSingleton::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::persistance::KeyValuePersistance::KeyValuePersistanceDyn>>);
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::pauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                jcall!(keyValuePersistance).save(self.abeClientInformation.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getCurrentStateHashtable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument });
                { let java_arguments = (false,); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::unPauseAppBackground(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            } else if match (&command, &crate::org::allbinary::game::score::displayable::HighScoreUtil::HighScoreUtil_SUBMIT_TEXTBOX_COMMAND.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(self.logUtil).putF(String::from("Submitted Score"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.COMMAND_ACTION.clone());
                if crate::java::lang::JavaSelf::java_interface_cast::<crate::org::allbinary::game::score::displayable::HighScoreTextBox::HighScoreTextBox, _>(&(displayable)).is_some() {
                    let mut highScoreTextBox: Option<Rc<RefCell<HighScoreTextBox>>> = (displayable).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<HighScoreTextBox>() }, "ClassCastException: not a HighScoreTextBox"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<HighScoreTextBox>) } });
                    jcall!(highScoreTextBox).submitted = true;
                }
                jcall!(allbinaryGameCanvasRunnableInterface).setHighScoreSubmitted(true);
                { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).CLOSE_AND_SHOW_GAME_CANVAS.clone(); java_field }).clone(), displayable.clone(),); <dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>::commandAction(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).DISPLAY_ABOUT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_receiver = self.aboutCommandProcessor.clone(); let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), ({ let java_field = jcall!(gameCommandsFactory).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getAboutCanvas(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>); java_argument },); jcall!(java_receiver).process(java_arguments.0, java_arguments.1, java_arguments.2); };
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).OPEN_WEB_URL.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(self.webCommandProcessor).process(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), ({ let java_field = jcall!(gameCommandsFactory).OPEN_WEB_URL.clone(); java_field }).clone(), crate::javax::microedition::lcdui::NullCanvas::NullCanvas_NULL_CANVAS.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            } else if match (&command, &({ let java_field = jcall!(gameCommandsFactory).TOGGLE_KEYBOARD.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut virtualKeyboardEventHandler: Option<Rc<RefCell<VirtualKeyboardEventHandler>>> = VirtualKeyboardEventHandler::getInstance();
                { let java_receiver = virtualKeyboardEventHandler.clone(); let java_arguments = (({ let java_field = jcall!(virtualKeyboardEventHandler).SHOW_EVENT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); jcall!(java_receiver).fireEvent(java_arguments.0); };
            } else if { let left = (jcall!(command).getLabel()).clone(); let right = (jcall!(({ let java_field = jcall!(gameCommandsFactory).TOGGLE_FULLSCREEN.clone(); java_field })).getLabel()).clone(); let mut left_units = left.encode_utf16(); let mut right_units = right.encode_utf16(); loop { match (left_units.next(), right_units.next()) { (Some(a), Some(b)) if a != b => break a as i32 - b as i32, (Some(_), Some(_)) => {}, (None, None) => break 0, _ => break left.encode_utf16().count() as i32 - right.encode_utf16().count() as i32 } } } == 0 {
                let mut mainFeatureFactory: Option<Rc<RefCell<MainFeatureFactory>>> = MainFeatureFactory::getInstance();
                let mut isFullScreen: bool = jcall!(self.features).isFeature(({ let java_field = jcall!(mainFeatureFactory).FULL_SCREEN.clone(); java_field }).clone());
                if isFullScreen {
                    jcall!(self.features).removeDefault(({ let java_field = jcall!(mainFeatureFactory).FULL_SCREEN.clone(); java_field }).clone());
                } else {
                    jcall!(self.features).addDefault(({ let java_field = jcall!(mainFeatureFactory).FULL_SCREEN.clone(); java_field }).clone());
                }
                { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::updateFullScreen(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonStrings).EXCEPTION_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(command).getLabel(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.midletStrings).COMMAND_ACTION.clone(); java_field }).clone(), crate::java_into_object(e.clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
            if !match (&command, &({ let java_field = jcall!(GameCommandsFactory::getInstance()).EXIT_COMMAND.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = (false,); crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn::exitProgress(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            }
            }
        }
    }
    

    pub fn updateFullScreen(&mut self) {
        let mut mainFeatureFactory: Option<Rc<RefCell<MainFeatureFactory>>> = MainFeatureFactory::getInstance();
        let mut isFullScreen: bool = jcall!(self.features).isFeature(({ let java_field = jcall!(mainFeatureFactory).FULL_SCREEN.clone(); java_field }).clone());
        let mut displayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> = jcall!({ let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getCurrent();
        if crate::java::lang::JavaSelf::java_interface_cast::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn, _>(&(displayable)).is_some() {
            let mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>> = (displayable).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            jcall!(canvas).setFullScreenMode(isFullScreen.clone());
        }
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    // throws Exception
    pub fn getInputMappingInstructionsCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> {
        return GameInputMappingInstructionsCanvas::new(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGameLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>);
    }
    

    // throws Exception
    pub fn getInputMappingCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> {
        return GameInputMappingCanvas::new(self.abeClientInformation.clone(), crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGameLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::getHelpPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>);
    }
    

    // throws Exception
    pub fn getAboutCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> {
        return BasicPaintablesCanvas::new(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), { let java_argument = ({ let java_field = jcall!(CanvasStrings::getInstance()).ABOUT.clone(); java_field }).clone(); java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGameLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = ({ let java_field = jcall!(AboutPaintableFactory::getInstance()).paintableArray.clone(); java_field }).clone(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>);
    }
    

    // throws Exception
    pub fn getHelpPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn createHighScoresCanvas(&mut self) -> Option<Rc<RefCell<HighScoresCanvas>>> {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn startGameCanvasRunnableInterface(&mut self) {
        let mut threadFactoryUtil: Option<Rc<RefCell<ThreadFactoryUtil>>> = ThreadFactoryUtil::getInstance();
        self.thread = { let java_value = (jcall!(threadFactoryUtil).getInstanceGameCanvasRunnable(self.allbinaryGameCanvasRunnableInterface.clone())).clone(); java_value };
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Thread Priority: ")).appendint({ let java_argument = ((jcall!(self.thread).getPriority()) as i32); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("startGameCanvasRunnableInterface"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        jcall!(self.allbinaryGameCanvasRunnableInterface).setThread(self.thread.clone());
        jcall!(threadFactoryUtil).start(self.thread.clone());
    }
    

    // throws Exception
    pub fn stopGameCanvasRunnableInterface(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).STOP_GAME_CANVAS_RUNNABLE_INTERFACE.clone(); java_field }).clone());
        jcall!(GameNotificationEventHandler::getInstance()).removeAllListeners();
        jcall!(ColorChangeEventHandler::getInstance()).removeAllListeners();
        GameEventHandlerUtil::removeAllListeners();
        let mut gameCanvasRunnableInterface: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> = self.allbinaryGameCanvasRunnableInterface.clone();
        if !match (&gameCanvasRunnableInterface, &crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Set Running False: ")).append({ let java_argument = jcall!(gameCanvasRunnableInterface).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).STOP_GAME_CANVAS_RUNNABLE_INTERFACE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            jcall!(gameCanvasRunnableInterface).setRunning(false);
        } else {
            jcall!(self.logUtil).putF(String::from("StopGame - Could Not Stop"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).STOP_GAME_CANVAS_RUNNABLE_INTERFACE.clone(); java_field }).clone());
        }
        jcall!(ThreadUtil::getInstance()).join(self.thread.clone());
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        if { let java_receiver = self.features.clone(); let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::getInstance()).LOAD_ALL.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
            jcall!(progressCanvas).addNormalPortion(50, String::from("Stopped Game Runnable"));
        } else {
            jcall!(progressCanvas).addNormalPortion(50, String::from("Stopped Main Runnable"));
        }
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).END.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).STOP_GAME_CANVAS_RUNNABLE_INTERFACE.clone(); java_field }).clone());
    }
    

    pub fn getGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        return self.allbinaryGameCanvasRunnableInterface.clone();
    }
    

    pub fn setGameCanvasRunnableInterface(&mut self, mut gameCanvasRunnableInterface: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>>) {
        self.allbinaryGameCanvasRunnableInterface = gameCanvasRunnableInterface.clone();
    }
    

    pub fn createGameLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> {
        let mut gameInfo: Option<Rc<RefCell<GameInfo>>> = GameInfo::new({ let java_argument = ({ let java_field = jcall!(GameTypeFactory::getInstance()).SINGLE_PLAYER.clone(); java_field }).clone(); java_argument }, unsafe { crate::org::allbinary::game::GameMode::GameMode_SERVER.clone() }.clone(), { let java_argument = ({ let java_field = jcall!(PlayerTypesFactory::getInstance()).PLAYER_TYPE_ONE.clone(); java_field }).clone(); java_argument }, 1, 1);
        return AllBinaryGameLayerManager::new(({ let java_field = jcall!(self.basicColorFactory).BLACK.clone(); java_field }).clone(), ({ let java_field = jcall!(self.basicColorFactory).WHITE.clone(); java_field }).clone(), gameInfo.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>);
    }
    

    pub fn getGameOptionsForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>> {
        let mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> = { let java_arguments = (); crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn::createGameLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        return jcall!(GameOptionsFormFactory::getInstance()).init(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))), String::from("Game Options"), { let java_argument = jcall!(layerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(layerManager).getForegroundBasicColor(); java_argument });
    }
    

    // throws Exception
    pub fn save(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).SAVE.clone(); java_field }).clone());
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = { let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getCurrentStateHashtable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!(GamePersistanceSingleton::getInstance()).save(self.abeClientInformation.clone(), hashtable.clone());
    }
    

    // throws Exception
    pub fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getCurrentStateHashtable"));
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashtable();
        if !match (&self.allbinaryGameCanvasRunnableInterface, &crate::org::allbinary::game::displayable::canvas::NullGameCanvasRunnable::NullGameCanvasRunnable_NULL_GAME_CANVAS_RUNNABLE.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut currentHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(self.allbinaryGameCanvasRunnableInterface).getCurrentStateHashtable();
            let mut enumeration: Option<Rc<RefCell<dyn Enumeration>>> = jcall!(currentHashtable).keys();
            let mut key: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = None;
            while jcall!(self.enumerationUtil).hasMoreElements(enumeration.clone()) {
                key = { let java_value = (jcall!(self.enumerationUtil).nextElement(enumeration.clone())).clone(); java_value };
                jcall!(hashtable).put(key.clone(), { let java_argument = jcall!(currentHashtable).get(key.clone()); java_argument });
            }
        }
        return hashtable.clone();
    }
    

    pub fn setLoadGameForm(&mut self, mut loadGameForm: Option<Rc<RefCell<LoadGameForm>>>) {
        self.loadGameForm = loadGameForm.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>);
    }
    

    pub fn getLoadGameForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>> {
        return self.loadGameForm.clone();
    }
    

    pub fn setResized(&mut self, mut resized: bool) {
        self.resized = resized.clone();
    }
    

    pub fn isResized(&mut self) -> bool {
        return self.resized.clone();
    }
    

    pub fn isDemoLoading(&mut self) -> bool {
        if self.startedBefore {
            return false;
        }
        let mut displayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> = jcall!({ let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getCurrent();
        if crate::java::lang::JavaSelf::java_interface_cast::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn, _>(&(displayable)).is_some() {
            let mut demoCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>>> = (displayable).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            if jcall!(demoCanvas).isDemoLoading() {
                return true;
            }
        }
        return false;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn CommandListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn CommandListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::midlet::GameMidlet::GameMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " GameMidlet ProgressMidlet AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ProgressMidlet::default_struct(),
            enumerationUtil: None,
            basicColorFactory: None,
            features: None,
            midletStrings: None,
            myCommandsFactory: None,
            gameStrings: None,
            gameAdStateFactory: None,
            gameStateFactory: None,
            tsUtil: None,
            DISPLAYABLE: String::new(),
            COMMAND_NAME: String::new(),
            NO_COMMAND: String::new(),
            NO_DISPLAYABLE: String::new(),
            COMMAND_ACTION: String::new(),
            PAUSE_APP_BACKGROUND: String::new(),
            UN_PAUSE_APP_BACKGROUND: String::new(),
            aboutCommandProcessor: None,
            webCommandProcessor: None,
            gameMidletStateFactory: None,
            gameStartTimeHelper: None,
            fullScreenUtil: None,
            debugInterface: None,
            allbinaryGameCanvasRunnableInterface: None,
            thread: None,
            loadGameForm: None,
            isFullScreen: false,
            resized: false,
            startedBefore: false,
        }
    }
}
impl std::ops::Deref for GameMidlet {
    type Target = ProgressMidlet;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameMidlet {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait GameMidletDyn: crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn + crate::javax::microedition::lcdui::CommandListener::CommandListener {
    fn as_GameMidlet(&self) -> &GameMidlet;
    fn as_GameMidlet_mut(&mut self) -> &mut GameMidlet;
    fn init(&mut self) { GameMidlet::init(self.as_GameMidlet_mut()) }
    fn setDemo(&mut self) { GameMidlet::setDemo(self.as_GameMidlet_mut()) }
    fn createGame(&mut self) { GameMidlet::createGame(self.as_GameMidlet_mut()) }
    fn mediaShutdown(&mut self) { GameMidlet::mediaShutdown(self.as_GameMidlet_mut()) }
    fn stopAll(&mut self) { GameMidlet::stopAll(self.as_GameMidlet_mut()) }
    fn pauseAppBackground(&mut self, mut background: bool) { GameMidlet::pauseAppBackground(self.as_GameMidlet_mut(), background) }
    fn unPauseApp(&mut self) { GameMidlet::unPauseApp(self.as_GameMidlet_mut()) }
    fn unPauseAppBackground(&mut self, mut background: bool) { GameMidlet::unPauseAppBackground(self.as_GameMidlet_mut(), background) }
    fn updateFullScreen(&mut self) { GameMidlet::updateFullScreen(self.as_GameMidlet_mut()) }
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { GameMidlet::onEvent(self.as_GameMidlet_mut(), eventObject) }
    fn getInputMappingInstructionsCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> { GameMidlet::getInputMappingInstructionsCanvas(self.as_GameMidlet_mut()) }
    fn getInputMappingCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> { GameMidlet::getInputMappingCanvas(self.as_GameMidlet_mut()) }
    fn getAboutCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> { GameMidlet::getAboutCanvas(self.as_GameMidlet_mut()) }
    fn getHelpPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::paint::help::HelpPaintable::HelpPaintableDyn>>> { GameMidlet::getHelpPaintable(self.as_GameMidlet_mut()) }
    fn createHighScoresCanvas(&mut self) -> Option<Rc<RefCell<HighScoresCanvas>>> { GameMidlet::createHighScoresCanvas(self.as_GameMidlet_mut()) }
    fn startGameCanvasRunnableInterface(&mut self) { GameMidlet::startGameCanvasRunnableInterface(self.as_GameMidlet_mut()) }
    fn stopGameCanvasRunnableInterface(&mut self) { GameMidlet::stopGameCanvasRunnableInterface(self.as_GameMidlet_mut()) }
    fn getGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> { GameMidlet::getGameCanvasRunnableInterface(self.as_GameMidlet_mut()) }
    fn setGameCanvasRunnableInterface(&mut self, mut gameCanvasRunnableInterface: Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>>) { GameMidlet::setGameCanvasRunnableInterface(self.as_GameMidlet_mut(), gameCanvasRunnableInterface) }
    fn createGameLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> { GameMidlet::createGameLayerManager(self.as_GameMidlet_mut()) }
    fn getGameOptionsForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>> { GameMidlet::getGameOptionsForm(self.as_GameMidlet_mut()) }
    fn save(&mut self) { GameMidlet::save(self.as_GameMidlet_mut()) }
    fn setLoadGameForm(&mut self, mut loadGameForm: Option<Rc<RefCell<LoadGameForm>>>) { GameMidlet::setLoadGameForm(self.as_GameMidlet_mut(), loadGameForm) }
    fn getLoadGameForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>> { GameMidlet::getLoadGameForm(self.as_GameMidlet_mut()) }
    fn isDemoLoading(&mut self) -> bool { GameMidlet::isDemoLoading(self.as_GameMidlet_mut()) }
}
impl GameMidletDyn for GameMidlet {
    fn as_GameMidlet(&self) -> &GameMidlet { self }
    fn as_GameMidlet_mut(&mut self) -> &mut GameMidlet { self }
}

impl crate::javax::microedition::midlet::MIDlet::MIDletDyn for GameMidlet {
    fn as_MIDlet(&self) -> &crate::javax::microedition::midlet::MIDlet::MIDlet { &self.base.base.base }
    fn as_MIDlet_mut(&mut self) -> &mut crate::javax::microedition::midlet::MIDlet::MIDlet { &mut self.base.base.base }
    fn startApp(&mut self) { Self::startApp(self) }
    fn pauseApp(&mut self) { Self::pauseApp(self) }
    fn destroyApp(&mut self, mut unconditional: bool) { Self::destroyApp(self, unconditional) }
    fn isResized(&mut self) -> bool { Self::isResized(self) }
    fn setResized(&mut self, mut resized: bool) { Self::setResized(self, resized) }
}
impl crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn for GameMidlet {
    fn as_AllBinaryMidlet(&self) -> &crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &self.base.base }
    fn as_AllBinaryMidlet_mut(&mut self) -> &mut crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet { &mut self.base.base }
    fn destroyAppInRunnable(&mut self, mut unconditional: bool, mut isProgress: bool) { Self::destroyAppInRunnable(self, unconditional, isProgress) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getCurrentStateHashtable(self) }
}
impl crate::org::allbinary::midlet::ProgressMidlet::ProgressMidletDyn for GameMidlet {
    fn as_ProgressMidlet(&self) -> &crate::org::allbinary::midlet::ProgressMidlet::ProgressMidlet { &self.base }
    fn as_ProgressMidlet_mut(&mut self) -> &mut crate::org::allbinary::midlet::ProgressMidlet::ProgressMidlet { &mut self.base }
}


