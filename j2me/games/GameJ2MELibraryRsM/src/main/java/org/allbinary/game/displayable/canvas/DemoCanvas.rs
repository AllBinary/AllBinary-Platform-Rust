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
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Command::Command;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Item::Item;
use crate::org::allbinary::J2MEUtil::J2MEUtil;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::IndexedAnimationBehavior::IndexedAnimationBehavior;
use crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimation;
use crate::org::allbinary::business::advertisement::GameAdStateFactory::GameAdStateFactory;
use crate::org::allbinary::canvas::BaseGameStatistics::BaseGameStatistics;
use crate::org::allbinary::canvas::CustomGameMenuUtil::CustomGameMenuUtil;
use crate::org::allbinary::canvas::FullScreenUtil::FullScreenUtil;
use crate::org::allbinary::canvas::GameStatisticsFactory::GameStatisticsFactory;
use crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas;
use crate::org::allbinary::game::GameAdState::GameAdState;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::game::commands::GameCommandsFactory::GameCommandsFactory;
use crate::org::allbinary::game::configuration::event::ChangedGameFeatureListener::ChangedGameFeatureListener;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureFactory::GameFeatureFactory;
use crate::org::allbinary::game::configuration::feature::InputFeatureFactory::InputFeatureFactory;
use crate::org::allbinary::game::configuration::feature::MainFeatureFactory::MainFeatureFactory;
use crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactory;
use crate::org::allbinary::game::init::GameInitializationUtil::GameInitializationUtil;
use crate::org::allbinary::game::input::GameInputStrings::GameInputStrings;
use crate::org::allbinary::game::input::GameKey::GameKey;
use crate::org::allbinary::game::input::GameKeyFactory::GameKeyFactory;
use crate::org::allbinary::game::input::PlatformInputMappingFactory::PlatformInputMappingFactory;
use crate::org::allbinary::game::input::event::DownGameKeyEventHandler::DownGameKeyEventHandler;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::input::event::GameKeyEventFactory::GameKeyEventFactory;
use crate::org::allbinary::game::input::event::GameKeyEventHandler::GameKeyEventHandler;
use crate::org::allbinary::game::input::event::UpGameKeyEventHandler::UpGameKeyEventHandler;
use crate::org::allbinary::game::input::mapping::InputToGameKeyMapping::InputToGameKeyMapping;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::SWTUtil::SWTUtil;
use crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidlet;
use crate::org::allbinary::game::score::HighScoreCommands::HighScoreCommands;
use crate::org::allbinary::game::score::HighScores::HighScores;
use crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface;
use crate::org::allbinary::game::score::HighScoresHelper::HighScoresHelper;
use crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase;
use crate::org::allbinary::game::score::HighScoresPaintable::HighScoresPaintable;
use crate::org::allbinary::game::score::NullHighScoresSingletonFactory::NullHighScoresSingletonFactory;
use crate::org::allbinary::game::state::GameState::GameState;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::ResizableListenerHandler::ResizableListenerHandler;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::displayable::command::MyCommandsFactory::MyCommandsFactory;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEvent::DisplayChangeEvent;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEventHandler::DisplayChangeEventHandler;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEventListener::DisplayChangeEventListener;
use crate::org::allbinary::graphics::displayable::screen::FullScreenPaintableFactory::FullScreenPaintableFactory;
use crate::org::allbinary::graphics::form::CommandCurrentSelectionFormFactory::CommandCurrentSelectionFormFactory;
use crate::org::allbinary::graphics::form::FormType::FormType;
use crate::org::allbinary::graphics::form::FormTypeFactory::FormTypeFactory;
use crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm;
use crate::org::allbinary::graphics::form::ScrollSelectionFormNoneFactory::ScrollSelectionFormNoneFactory;
use crate::org::allbinary::graphics::form::item::CommandTextItemArrayFactory::CommandTextItemArrayFactory;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::org::allbinary::graphics::opengles::CurrentDisplayableFactory::CurrentDisplayableFactory;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureFactory::OpenGLFeatureFactory;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureUtil::OpenGLFeatureUtil;
use crate::org::allbinary::graphics::opengles::OpenGLThreadUtil::OpenGLThreadUtil;
use crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintable;
use crate::org::allbinary::graphics::paint::NullPaintable::NullPaintable;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface;
use crate::org::allbinary::graphics::paint::StatePaintable::StatePaintable;
use crate::org::allbinary::graphics::paint::StatePaintableFactory::StatePaintableFactory;
use crate::org::allbinary::input::motion::gesture::observer::BasicMotionGesturesHandler::BasicMotionGesturesHandler;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::system::os::OperatingSystemFactory::OperatingSystemFactory;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::logic::system::security::licensing::InApplicationPurchaseFactory::InApplicationPurchaseFactory;
use crate::org::allbinary::logic::system::security::licensing::LockableFeature::LockableFeature;
use crate::org::allbinary::logic::system::security::licensing::LockableFeatureFactory::LockableFeatureFactory;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::media::audio::AllBinaryMediaManager::AllBinaryMediaManager;
use crate::org::allbinary::media::audio::EarlySoundsFactory::EarlySoundsFactory;
use crate::org::allbinary::media::audio::PrimaryPlayerQueueFactory::PrimaryPlayerQueueFactory;
use crate::org::allbinary::media::audio::SecondaryPlayerQueueFactory::SecondaryPlayerQueueFactory;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::thread::NullThread::NullThread;
use crate::org::allbinary::thread::ThreadFactoryUtil::ThreadFactoryUtil;
use crate::org::allbinary::thread::ThreadUtil::ThreadUtil;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use super::GameCanvasRunnableInterface::GameCanvasRunnableInterface;
use super::MenuListener::MenuListener;
use super::DemoPaintableInterface::DemoPaintableInterface;
use super::FormUtil::FormUtil;
use super::AllBinaryGameCanvas::AllBinaryGameCanvas;
use super::BasicMenuInputProcessor::BasicMenuInputProcessor;
use super::DemoGameStartupRunnable::DemoGameStartupRunnable;
use super::GameRunnable::GameRunnable;
use super::CommandFormInputProcessor::CommandFormInputProcessor;
use super::DemoGameRunnable::DemoGameRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DemoCanvas {
    pub base: RunnableCanvas,
    pub basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>>,
    pub myCommandsFactory: Option<Rc<RefCell<MyCommandsFactory>>>,
    pub gameAdStateFactory: Option<Rc<RefCell<GameAdStateFactory>>>,
    pub gameInputStrings: Option<Rc<RefCell<GameInputStrings>>>,
    pub gameStateFactory: Option<Rc<RefCell<GameStateFactory>>>,
    pub threadFactoryUtil: Option<Rc<RefCell<ThreadFactoryUtil>>>,
    pub formUtil: Option<Rc<RefCell<FormUtil>>>,
    pub fullscreenPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub basicGameDemoPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>>,
    pub specialAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>>>,
    pub paintedSpecialAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
    pub fullScreenUtil: Option<Rc<RefCell<FullScreenUtil>>>,
    pub gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>,
    pub highScoresHelper: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>>,
    pub realHighScoresPaintable: Option<Rc<RefCell<HighScoresPaintable>>>,
    pub highScoresPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub state: i32,
    pub canvasThread: Option<Rc<RefCell<Thread>>>,
    pub timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub basicColor: Option<Rc<RefCell<BasicColor>>>,
    pub abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>,
    pub highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>,
    pub menuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>,
    pub menuForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>,
    pub gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>,
    pub initialized: bool,
    pub demoGameRunnable: Option<Rc<RefCell<DemoGameStartupRunnable>>>,
    pub defaultPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub paintableInterface: Option<Rc<RefCell<dyn PaintableInterface>>>,
    pub overlayPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>>,
    pub progressPaintable: Option<Rc<RefCell<dyn PaintableInterface>>>,
    pub tempWait: i32,
    pub inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>,
    pub gameRunnable: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>>,
    pub isSingleKeyRepeatableProcessing: bool,
    pub NONE: Option<Rc<RefCell<GameKey>>>,
    pub gameKeyEventFactory: Option<Rc<RefCell<GameKeyEventFactory>>>,
    pub lastKeyNotMapped: i32,
    pub SET_STATE: String,
    pub baseGameStatistics: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::BaseGameStatistics::BaseGameStatisticsDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DemoCanvas
impl crate::java::lang::JavaCycles::JavaTrace for DemoCanvas {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myCommandsFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameAdStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInputStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.threadFactoryUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.formUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.fullscreenPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicGameDemoPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.specialAnimationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.paintedSpecialAnimationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.fullScreenUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameCanvas, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.realHighScoresPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.canvasThread, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.timeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.abeClientInformation, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresFactoryInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.menuInputProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.menuForm, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInitializationInterfaceFactoryInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.demoGameRunnable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.defaultPaintableInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.paintableInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.overlayPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.progressPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputToGameKeyMapping, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameRunnable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEventFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.baseGameStatistics, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myCommandsFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameAdStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInputStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.threadFactoryUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.formUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.fullscreenPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicGameDemoPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.specialAnimationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.paintedSpecialAnimationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.fullScreenUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameCanvas);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.realHighScoresPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.canvasThread);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.timeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.abeClientInformation);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresFactoryInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.menuInputProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.menuForm);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInitializationInterfaceFactoryInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.demoGameRunnable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.defaultPaintableInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.paintableInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.overlayPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.progressPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputToGameKeyMapping);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameRunnable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEventFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.baseGameStatistics);
    }
}

pub static DemoCanvas_id: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 0);
pub static DemoCanvas_BOT_GAME_STATS: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Bot Game Statistics: "));
pub static DemoCanvas_TYPE: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 3);
impl GameCanvasRunnableInterface for DemoCanvas {
    fn getTitle(&mut self) -> String { Self::getTitle(self) }
    fn isInitialized(&mut self) -> bool { Self::isInitialized(self) }
    fn isPaused(&mut self) -> bool { Self::isPaused(self) }
    fn unPause(&mut self) { Self::unPause(self) }
    fn pause(&mut self) { Self::pause(self) }
    fn isHighScoreSubmitted(&mut self) -> bool { Self::isHighScoreSubmitted(self) }
    fn setHighScoreSubmitted(&mut self, mut isNotUsed: bool) { Self::setHighScoreSubmitted(self, isNotUsed) }
    fn processGameOver(&mut self) { Self::processGameOver(self) }
    fn isGameOver(&mut self) -> bool { Self::isGameOver(self) }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getCurrentStateHashtable(self) }
    fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getLoadStateHashtable(self) }
    fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) { Self::setLoadStateHashtable(self, hashtable) }
    fn getType(&mut self) -> i32 { Self::getType(self) }
}
impl crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener for DemoCanvas {
    fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) { Self::itemStateChanged(self, item) }
}
impl crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface for DemoCanvas {
    fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) { Self::setGameState(self, gameState) }
    fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> { Self::getGameState(self) }
}
impl PaintableInterface for DemoCanvas {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}
impl crate::org::allbinary::thread::RunnableInterface::RunnableInterface for DemoCanvas {
    fn isRunning(&mut self) -> bool { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::isRunning(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self)) }
    fn setRunning(&mut self, mut running: bool) { Self::setRunning(self, running) }
    fn setThread(&mut self, p1: Option<Rc<RefCell<crate::java::lang::Thread::Thread>>>) { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::setThread(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self), p1) }
}
impl crate::Runnable for DemoCanvas {
    fn run(&mut self) { Self::run(self) }
}
impl MenuListener for DemoCanvas {
    fn open(&mut self) { Self::open(self) }
    fn close(&mut self) { Self::close(self) }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for DemoCanvas {
    fn getSourceId(&mut self) -> i32 { Self::getSourceId(self) }
}
impl DisplayChangeEventListener for DemoCanvas {
    fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) { Self::onDisplayChangeEvent(self, displayChangeEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for DemoCanvas {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}
impl DemoPaintableInterface for DemoCanvas {
    fn showGamePaintable(&mut self) { Self::showGamePaintable(self) }
}

impl DemoCanvas {
    pub fn thread_target(target: Option<Rc<RefCell<dyn crate::Runnable>>>) -> Option<Rc<RefCell<dyn crate::Runnable>>> {
        struct CanvasThread(Rc<RefCell<dyn DemoCanvasDyn>>);
        impl crate::Runnable for CanvasThread {
            fn run(&mut self) { DemoCanvas::runOnReference(Some(self.0.clone())); }
        }
        if let Some(canvas) = crate::java::lang::JavaSelf::java_interface_cast::<dyn DemoCanvasDyn, _>(&target) {
            Some(Rc::new(RefCell::new(CanvasThread(canvas))))
        } else { crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas::thread_target(target) }
    }

    

    pub fn new_struct(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut paintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut overlayPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>, mut isContinue: bool) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(abeClientInformation, commandListener, highScoresFactoryInterface, paintable, overlayPaintable, gameInitializationInterfaceFactoryInterface, isContinue);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut paintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut overlayPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>, mut isContinue: bool) {
        let this: &mut Self = self;
    this.base.init_struct(commandListener.clone(), { let java_argument = ({ let java_field = jcall!(CurrentDisplayableFactory::getInstance()).DEFAULT_CHILD_NAME_LIST.clone(); java_field }).clone(); java_argument }, true);
        this.basicColorFactory = BasicColorFactory::getInstance();
        this.myCommandsFactory = MyCommandsFactory::getInstance();
        this.gameAdStateFactory = GameAdStateFactory::getInstance();
        this.gameInputStrings = GameInputStrings::getInstance();
        this.gameStateFactory = GameStateFactory::getInstance();
        this.threadFactoryUtil = ThreadFactoryUtil::getInstance();
        this.formUtil = FormUtil::getInstance();
        this.fullscreenPaintable = ({ let java_field = jcall!(FullScreenPaintableFactory::getInstance()).paintable.clone(); java_field }).clone();
        this.basicGameDemoPaintable = StatePaintableFactory::getInstance();
        this.specialAnimationInterface = SpecialAnimation::getInstance();
        this.paintedSpecialAnimationInterface = SpecialAnimation::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
        this.fullScreenUtil = FullScreenUtil::getInstance();
        this.gameCanvas = NullGameCanvas::NullGameCanvas::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>);
        this.highScoresHelper = HighScoresHelper::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>);
        this.realHighScoresPaintable = HighScoresPaintable::new();
        this.highScoresPaintable = NullPaintable::getInstance();
        this.state = 0;
        this.canvasThread = crate::org::allbinary::thread::NullThread::NullThread_NULL_THREAD.with(Clone::clone).clone();
        this.timeDelayHelper = TimeDelayHelper::new(6000).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.basicColor = ({ let java_field = jcall!(this.basicColorFactory).RED.clone(); java_field }).clone();
        this.menuInputProcessor = NoMenuInputProcessor::NoMenuInputProcessor::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>);
        this.menuForm = ScrollSelectionForm::getNullScrollSelectionForm();
        this.defaultPaintableInterface = NullPaintable::getInstance();
        this.paintableInterface = NullPaintable::getInstance().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
        this.progressPaintable = ProgressCanvasFactory::getLazyInstance();
        this.tempWait = ({ let java_field = jcall!(NullWaitGameRunnable::NullWaitGameRunnable::getInstance()).as_GameRunnable_mut().WAIT.clone(); java_field }).clone();
        this.inputToGameKeyMapping = jcall!({ let receiver = jcall!(PlatformInputMappingFactory::getInstance()).getPersistentInputMappingInstance(); receiver }).getInputMapping();
        this.gameRunnable = NullWaitGameRunnable::NullWaitGameRunnable::getInstance();
        this.isSingleKeyRepeatableProcessing = jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_REPEAT_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        this.NONE = ({ let java_field = jcall!(GameKeyFactory::getInstance()).NONE.clone(); java_field }).clone();
        this.gameKeyEventFactory = GameKeyEventFactory::getInstance();
        this.lastKeyNotMapped = -1;
        this.SET_STATE = String::from("setState");
        this.baseGameStatistics = GameStatisticsFactory::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::BaseGameStatistics::BaseGameStatisticsDyn>>);
        // super(...) is in the struct literal above
        this.abeClientInformation = abeClientInformation.clone();
        { let java_arguments = (({ let java_field = jcall!(NullWaitGameRunnable::NullWaitGameRunnable::getInstance()).as_GameRunnable_mut().WAIT.clone(); java_field }).clone(),); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::setWait(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        this.gameInitializationInterfaceFactoryInterface = gameInitializationInterfaceFactoryInterface.clone();
        jcall!(GameInitializationUtil::getInstance()).initDemo(abeClientInformation.clone(), crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)), gameInitializationInterfaceFactoryInterface.clone());
        jcall!(ResizableListenerHandler::getInstance()).fireEvent(false);
        this.overlayPaintable = overlayPaintable.clone();
        this.highScoresFactoryInterface = highScoresFactoryInterface.clone();
        { let java_arguments = (paintable.clone(),); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::setDefaultPaintableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getDefaultPaintableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }.map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>); java_argument },); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::setPaintableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        if isContinue {
            { let java_arguments = (({ let java_field = jcall!(GameCommandsFactory::getInstance()).CONTINUE_COMMAND.clone(); java_field }).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        }
        if jcall!(ChangedGameFeatureListener::getInstance()).isChangedFeature(({ let java_field = jcall!(GameFeatureFactory::getInstance()).SOUND.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::mediaInit(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        }
        this.demoGameRunnable = DemoGameStartupRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
        jcall!(DisplayChangeEventHandler::getInstance()).addListenerInterface(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))));
    }

    pub fn new(mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut paintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut overlayPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>, mut isContinue: bool) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(abeClientInformation, commandListener, highScoresFactoryInterface, paintable, overlayPaintable, gameInitializationInterfaceFactoryInterface, isContinue);
        this
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonLabels).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(self.displayInfo).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.canvasStrings).ON_DISPLAY_CHANGE_EVENT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            let mut scrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            if !crate::java::lang::JavaSelf::java_is_null(&(scrollSelectionForm)) {
                let mut formType: Option<Rc<RefCell<FormType>>> = jcall!(FormTypeFactory::getInstance()).getFormType();
                let mut rectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(self.formUtil).createFormRectangle();
                jcall!(scrollSelectionForm).init(rectangle.clone(), formType.clone());
            }
            jcall!(self.overlayPaintable).init();
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.canvasStrings).ON_DISPLAY_CHANGE_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getCustomCommands(&mut self) -> Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> {
        let mut gameCommandsFactory: Option<Rc<RefCell<GameCommandsFactory>>> = GameCommandsFactory::getInstance();
        if J2MEUtil::isHTML() {
            let mut commandArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = vec![crate::java_into_object(({ let java_field = jcall!(gameCommandsFactory).START_COMMAND.clone(); java_field }).clone()), crate::java_into_object(({ let java_field = jcall!(HighScoreCommands::getInstance()).DISPLAY.clone(); java_field }).clone()), crate::java_into_object(crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas_DISPLAY.with(Clone::clone).clone()), crate::java_into_object(({ let java_field = jcall!(gameCommandsFactory).DISPLAY_ABOUT.clone(); java_field }).clone())];
            return commandArray.clone();
        } else {
            let mut commandList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(commandList).add(crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(gameCommandsFactory).START_COMMAND.clone(); java_field }).clone()));
            let mut inApplicationPurchaseFactory: Option<Rc<RefCell<InApplicationPurchaseFactory>>> = InApplicationPurchaseFactory::getInstance();
            if jcall!(inApplicationPurchaseFactory).isEnabled() {
                let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(LockableFeatureFactory::getInstance()).getList();
                if ({ let java_value = jcall!(list).size() > 0; java_value }) && !{ let java_receiver = inApplicationPurchaseFactory.clone(); let java_arguments = ({ let java_object = (jcall!(list).get(0)).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); boxed.downcast_ref::<Option<Rc<RefCell<LockableFeature>>>>().expect("ClassCastException").clone() }) },); let java_result = jcall!(java_receiver).isPurchased(java_arguments.0); java_result } {
                    jcall!(commandList).add(crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(gameCommandsFactory).BUY_COMMAND.clone(); java_field }).clone()));
                }
            }
            { let java_receiver = commandList.clone(); let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(HighScoreCommands::getInstance()).DISPLAY.clone(); java_field }).clone()),); jcall!(java_receiver).add(java_arguments.0); };
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut isOverScan: bool = jcall!({ let receiver = jcall!(OperatingSystemFactory::getInstance()).getOperatingSystemInstance(); receiver }).as_GenericOperatingSystem_mut().isOverScan();
                if unsafe { crate::org::allbinary::game::layer::SWTUtil::SWTUtil_isSWT.clone() } {
                    jcall!(commandList).add(crate::java::lang::JavaSelf::java_box_reference(crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas_DISPLAY.with(Clone::clone).clone()));
                } else if !isOverScan {
                    jcall!(commandList).add(crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(gameCommandsFactory).DISPLAY_OPTIONS.clone(); java_field }).clone()));
                    jcall!(commandList).add(crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(gameCommandsFactory).DISPLAY_LOAD_FORM.clone(); java_field }).clone()));
                    jcall!(commandList).add(crate::java::lang::JavaSelf::java_box_reference(crate::org::allbinary::game::displayable::canvas::GameInputMappingCanvas::GameInputMappingCanvas_DISPLAY.with(Clone::clone).clone()));
                }
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                }
            }
            jcall!(commandList).add(crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(gameCommandsFactory).DISPLAY_ABOUT.clone(); java_field }).clone()));
            let mut commandArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(commandList).toArray();
            return commandArray.clone();
        }
    }
    

    pub fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) {
        { let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>::removeAllCommands(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut commandArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getCustomCommands(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut size: i32 = (commandArray.len() as i32).clone();
        for index in (0..size) {
            { let java_arguments = ({ let erased = (commandArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::javax::microedition::lcdui::Command::Command>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>) }) },); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
        CustomGameMenuUtil::add(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
        { let java_arguments = (cmdListener.clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::setCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn initPostPaint(&mut self) {
    }
    

    // throws Exception
    pub fn mediaInit(&mut self) {
        AllBinaryMediaManager::init({ let java_argument = EarlySoundsFactory::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::audio::SoundsFactoryInterface::SoundsFactoryInterface>>); java_argument });
    }
    

    pub fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    // throws Exception
    pub fn initMenu(&mut self) {
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::close(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut commandTextItemArrayFactory: Option<Rc<RefCell<CommandTextItemArrayFactory>>> = jcall!(DemoLimitedCommandTextItemArrayFactory::DemoLimitedCommandTextItemArrayFactory::getInstance()).getCommandTextItemArrayFactory();
        let mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>> = { let java_receiver = commandTextItemArrayFactory.clone(); let java_arguments = ({ let java_argument = crate::java::lang::JavaSelf::java_box_reference({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCommandStack(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }); java_argument }, ({ let java_field = jcall!(self.basicColorFactory).BLACK.clone(); java_field }).clone(), ({ let java_field = jcall!(self.basicColorFactory).WHITE.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).getInstance(java_arguments.0, java_arguments.1, java_arguments.2); java_result };
        let mut formType: Option<Rc<RefCell<FormType>>> = jcall!(FormTypeFactory::getInstance()).getFormType();
        let mut rectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(self.formUtil).createFormRectangle();
        PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonLabels).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(self.displayInfo).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("initMenu"));
        let mut scrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> = CommandCurrentSelectionFormFactory::getInstance(({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(), items.clone(), rectangle.clone(), formType.clone(), 15, true, ({ let java_field = jcall!(self.basicColorFactory).BLACK.clone(); java_field }).clone(), ({ let java_field = jcall!(self.basicColorFactory).WHITE.clone(); java_field }).clone());
        { let java_arguments = (scrollSelectionForm.clone(),); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::setMenuForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut formType2: Option<Rc<RefCell<FormType>>> = jcall!(FormTypeFactory::getInstance()).getFormType();
        let mut rectangle2: Option<Rc<RefCell<Rectangle>>> = jcall!(self.formUtil).createFormRectangle();
        jcall!(scrollSelectionForm).init(rectangle2.clone(), formType2.clone());
        if !match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &({ let java_value = ScrollSelectionFormNoneFactory::getInstance(); java_value })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (CommandFormInputProcessor::new(BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>), -1, crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::CommandFormInputProcessor::CommandFormInputProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>),); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::setMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::open(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn open(&mut self) {
        jcall!(BasicMotionGesturesHandler::getInstance()).addListenerInterface({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }); java_argument });
        jcall!(GameKeyEventHandler::getInstance()).addListener({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }); java_argument });
    }
    

    pub fn close(&mut self) {
        jcall!(BasicMotionGesturesHandler::getInstance()).removeListener({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }); java_argument });
        jcall!(GameKeyEventHandler::getInstance()).removeListener({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }); java_argument });
    }
    

    pub fn getSourceId(&mut self) -> i32 {
        return DemoCanvas_id.with(Clone::clone).clone();
    }
    

    pub fn keyPressed(&mut self, mut keyCode: i32) {
        { let java_arguments = (keyCode.clone(), 0,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::keyPressedByDevice(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyReleased(&mut self, mut keyCode: i32) {
        { let java_arguments = (keyCode.clone(), 0,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::keyReleasedByDevice(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyRepeated(&mut self, mut keyCode: i32) {
        { let java_arguments = (keyCode.clone(), 0,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::keyRepeatedByDevice(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
        { let java_arguments = (keyCode.clone(), false,); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::addGameKeyEvent(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyReleasedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
        { let java_arguments = (keyCode.clone(), false,); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::removeGameKeyEvent(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyRepeatedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
        if self.isSingleKeyRepeatableProcessing {
            { let java_arguments = (keyCode.clone(), true,); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::addGameKeyEvent(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
        }
    }
    

    pub fn addGameKeyEvent(&mut self, mut keyCode: i32, mut repeated: bool) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut gameKey: Option<Rc<RefCell<GameKey>>> = jcall!(self.inputToGameKeyMapping).getInstanceForCanvas(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), keyCode.clone());
            if !match (&gameKey, &self.NONE) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let source_id = self.getSourceId(); jcall!(self.gameKeyEventFactory).getInstanceForInputWithSourceId(source_id, gameKey.clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>)) };
                jcall!(DownGameKeyEventHandler::getInstance()).fireEvent(gameKeyEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            } else {
                if self.lastKeyNotMapped != keyCode {
                    self.lastKeyNotMapped = keyCode.clone();
                    { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.gameInputStrings).NO_KEY.clone(); java_field }).clone()).appendint(keyCode.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).ADD_KEY_EVENT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(String::from("Key Event Error"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).ADD_KEY_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn removeGameKeyEvent(&mut self, mut keyCode: i32, mut repeated: bool) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut gameKey: Option<Rc<RefCell<GameKey>>> = jcall!(self.inputToGameKeyMapping).getInstanceForCanvas(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), keyCode.clone());
            if !match (&gameKey, &self.NONE) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let source_id = self.getSourceId(); jcall!(self.gameKeyEventFactory).getInstanceForInputWithSourceId(source_id, gameKey.clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>)) };
                jcall!(UpGameKeyEventHandler::getInstance()).fireEvent(gameKeyEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            } else {
                { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.gameInputStrings).NO_KEY.clone(); java_field }).clone()).appendint(keyCode.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).REMOVE_KEY_EVENT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(String::from("Key Event Error"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).REMOVE_KEY_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // synchronized
    pub fn pause(&mut self) {
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::close(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (true,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::setPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.gameRunnable = { let java_value = (NullWaitGameRunnable::NullWaitGameRunnable::getInstance()).clone(); java_value };
        jcall!(self.gameCanvas).pause();
    }
    

    // synchronized
    pub fn unPause(&mut self) {
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::open(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!(self.gameCanvas).unPause();
        self.gameRunnable = { let java_value = (({ let java_field = jcall!(self.gameCanvas).as_AllBinaryGameCanvas_mut().gameRunnable.clone(); java_field })).clone(); java_value }.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>);
        { let java_arguments = (false,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::setPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn isPausable(&mut self) -> bool {
        if match (&jcall!(CurrentDisplayableFactory::getInstance()).getUsedRunnable(), &NullWaitGameRunnable::NullWaitGameRunnable::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn isGameOver(&mut self) -> bool {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone()).append(String::from(" since not a game")).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("isGameOver"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return false;
    }
    

    // throws Exception
    pub fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) {
        jcall!(self.logUtil).putF(String::from("Trying to continue a demo lol - only continue a game canvas not the demo"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setLoadStateHashtable"));
    }
    

    // throws Exception
    pub fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        jcall!(self.logUtil).putF(String::from("Trying to continue a demo lol - only continue a game canvas not the demo"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getLoadStateHashtable"));
        return ({ let java_field = jcall!(self.stdUtil).NULL_TABLE.clone(); java_field }).clone();
    }
    

    // throws Exception
    pub fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        jcall!(self.logUtil).putF(String::from("Trying to save the AI lol"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getCurrentStateHashtable"));
        return ({ let java_field = jcall!(self.stdUtil).NULL_TABLE.clone(); java_field }).clone();
    }
    

    pub fn setHighScoreSubmitted(&mut self, mut isNotUsed: bool) {
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.paintableInterface).paint(graphics.clone());
        jcall!(self.paintedSpecialAnimationInterface).paintXY(graphics.clone(), 0, 0);
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.highScoresPaintable), graphics.clone());
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getBasicGameDemoPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }), graphics.clone());
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.overlayPaintable), graphics.clone());
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.fullscreenPaintable), graphics.clone());
        jcall!(self.progressPaintable).paint(graphics.clone());
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.paintableInterface).paintThreed(graphics.clone());
        jcall!(self.paintedSpecialAnimationInterface).paintThreedXYZ(graphics.clone(), 0, 0, 0);
    }
    

    // synchronized
    pub fn processGameOver(&mut self) {
        jcall!(self.logUtil).putF(String::from("Not Implemented since not a game"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setGameOver"));
    }
    

    pub fn demoStateChange(&mut self) {
        let mut newState: i32 = self.state + 1;
        if newState > 2 {
            newState = 0;
        } else if newState == 2 {
            if !jcall!(self.highScoresHelper).isAnyHighScores() {
                newState = 0;
            } else {
                let mut highScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> = jcall!(self.highScoresHelper).getNextHighScores();
                if match (&highScores, &NullHighScoresSingletonFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    newState = 0;
                } else {
                    jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getRealHighScoresPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).setHighScores(highScores.clone());
                }
            }
        }
        { let java_arguments = (newState.clone(),); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::setState(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::updateDemoState(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn updateDemoState(&mut self) {
        PreLogUtil::put({ let java_argument = (jcall!(SmallIntegerSingletonFactory::getInstance()).createInstance(self.state.clone())).expect("NullPointerException").to_string(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.SET_STATE.clone());
        crate::org::allbinary::graphics::displayable::StateControlledInterface::StateControlledInterface::setState(&mut *jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getBasicGameDemoPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }), self.state.clone());
        if self.state == 0 {
            self.highScoresPaintable = { let java_value = (NullPaintable::getInstance()).clone(); java_value };
            self.paintedSpecialAnimationInterface = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getSpecialAnimationInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
            if ({ let java_value = !jcall!(self.demoGameRunnable).isRunning(); java_value }) && jcall!(self.gameCanvas).isInitialized() {
                jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getSpecialAnimationInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).reset();
            }
        } else if self.state == 1 {
            self.paintedSpecialAnimationInterface = { let java_value = (SpecialAnimation::getInstance()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>);
        } else if self.state == 2 {
            self.highScoresPaintable = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getRealHighScoresPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>);
        }
        let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
        jcall!(gameAdState).processPageAdState();
    }
    

    // throws Exception
    pub fn getNextRandom(&mut self) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn createGameLayerManager(&mut self, mut randomValue: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn createRunnable(&mut self, mut randomLevel: i32) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn create(&mut self) {
        PreLogUtil::put(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("create"));
        self.highScoresPaintable = { let java_value = (NullPaintable::getInstance()).clone(); java_value };
        let mut randomLevel: i32 = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getNextRandom(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        self.gameCanvas = ({ let java_arguments = (randomLevel.clone(),); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::createRunnable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) }).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        self.basicColor = { let java_value = (jcall!({ let receiver = jcall!(self.gameCanvas).getLayerManager(); receiver }).getForegroundBasicColor()).clone(); java_value };
        jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getRealHighScoresPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).setBasicColorP(self.basicColor.clone());
        jcall!(self.gameCanvas).setGameCanvasStartListener(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::DemoPaintableInterface::DemoPaintableInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))));
        let mut gameInfo: Option<Rc<RefCell<GameInfo>>> = jcall!({ let receiver = jcall!(self.gameCanvas).getLayerManager(); receiver }).getGameInfo();
        jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getHighScoresFactoryInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).fetchHighScores(gameInfo.clone(), self.highScoresHelper.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
    }
    

    // throws Exception
    pub fn start(&mut self) {
        let mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> = self.gameCanvas.clone();
        PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(String::from("Game Thread in DemoCanvas: ")).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(gameCanvas.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone());
        self.canvasThread = { let java_value = (jcall!(self.threadFactoryUtil).getInstanceGameCanvasRunnable(gameCanvas.clone().map(|_java_reference| -> Rc<RefCell<dyn GameCanvasRunnableInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }))).clone(); java_value };
        jcall!(self.gameCanvas).setThread(self.canvasThread.clone());
        jcall!(self.threadFactoryUtil).start(self.canvasThread.clone());
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::getWait(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) == ({ let java_field = jcall!(NullWaitGameRunnable::NullWaitGameRunnable::getInstance()).as_GameRunnable_mut().WAIT.clone(); java_field }) {
            { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getTempWait(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::setWait(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn preDemoProcess(&mut self) {
        if ({ let java_value = !{ let canvas = (self.gameCanvas).clone(); let ready = canvas.as_ref().expect("null game canvas").try_borrow_mut().is_ok_and(|mut canvas| canvas.isInitialized()); ready }; java_value }) || jcall!(self.gameCanvas).getTitle() == crate::org::allbinary::game::displayable::canvas::NullGameCanvas::NullGameCanvas_NO_GAME.with(Clone::clone) {
            if AllBinaryMediaManager::update() {
                if !jcall!(PrimaryPlayerQueueFactory::getInstance()).process() {
                    jcall!(SecondaryPlayerQueueFactory::getInstance()).process();
                }
            }
        }
        jcall!(self.overlayPaintable).update();
    }
    

    // throws Exception
    pub fn process(&mut self) {
        self.base.process();
        jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).processInputList();
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::preDemoProcess(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        if self.state == 0 {
            let mut indexedAnimationBehavior: Option<Rc<RefCell<IndexedAnimationBehavior>>> = ((jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getSpecialAnimationInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getAnimationBehavior()).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<IndexedAnimationBehavior>() }, "ClassCastException: not a IndexedAnimationBehavior"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<IndexedAnimationBehavior>) } }));
            if ({ let java_field = jcall!(indexedAnimationBehavior).loopIndex.clone(); java_field }) < 1 {
                jcall!(self.timeDelayHelper).setStartTimeTNT();
            }
            let mut demoGameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>> = ({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            if ({ let java_value = !match (&self.gameCanvas, &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && jcall!(self.gameCanvas).isGameOver() {
                { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::stopGameDemo(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                let mut randomLevel: i32 = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getNextRandom(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                let mut gameInfo: Option<Rc<RefCell<GameInfo>>> = jcall!({ let receiver = jcall!(self.gameCanvas).getLayerManager(); receiver }).getGameInfo();
                jcall!(gameInfo).setCurrentLevel(randomLevel.clone());
                jcall!(self.gameCanvas).setGameOver(false);
                { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::start(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            } else if ({ let java_value = match (&self.gameCanvas, &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && jcall!(demoGameMidlet).isReady() {
                if !jcall!(self.demoGameRunnable).isRunning() {
                    { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::startDemoGame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                    jcall!(self.demoGameRunnable).setRunning(true);
                    let mut thread: Option<Rc<RefCell<Thread>>> = jcall!(self.threadFactoryUtil).getInstanceForRunnable(self.demoGameRunnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>));
                    jcall!(self.demoGameRunnable).setThread(thread.clone());
                    jcall!(self.threadFactoryUtil).start(thread.clone());
                }
            }
        }
    }
    

    // throws Exception
    pub fn startDemoGame(&mut self) {
        DemoCanvasProgressUtil::DemoCanvasProgressUtil::showProgress(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
    }
    

    // throws Exception
    pub fn stopGameDemo(&mut self) {
        if !match (&self.gameCanvas, &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.logUtil).putF(String::from("Set Running False"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("stopGameDemo"));
            jcall!(self.gameCanvas).setRunning(false);
        }
        crate::org::allbinary::thread::ThreadUtil::ThreadUtil::join_reference(self.canvasThread.clone());
    }
    

    pub fn showGamePaintable(&mut self) {
        let mut METHOD_NAME: String = String::from("showGamePaintable");
        PreLogUtil::put(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
        let mut isDefault: bool = J2MEUtil::isHTML();
        if ({ let java_value = ({ let java_value = !match (&self.gameCanvas, &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && (jcall!(self.gameCanvas).isRunning() || isDefault || unsafe { crate::org::allbinary::game::layer::SWTUtil::SWTUtil_isSWT.clone() }); java_value }) && !(jcall!(self.gameCanvas).getType() == crate::org::allbinary::game::displayable::canvas::NullGameCanvas::NullGameCanvas_TYPE.with(Clone::clone)) {
            self.gameRunnable = { let java_value = (({ let java_field = jcall!(self.gameCanvas).as_AllBinaryGameCanvas_mut().gameRunnable.clone(); java_field })).clone(); java_value }.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>);
            PreLogUtil::put(String::from("Showing Game"), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
            { let java_arguments = (self.gameCanvas.clone().map(|_java_reference| -> Rc<RefCell<dyn PaintableInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }),); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::setPaintableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            self.gameRunnable = { let java_value = (NullWaitGameRunnable::NullWaitGameRunnable::getInstance()).clone(); java_value };
            PreLogUtil::put(String::from("Not Showing Game"), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
            { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::getDefaultPaintableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>); java_argument },); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::setPaintableInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn isReadyForStateChange(&mut self) -> bool {
        return ({ let java_value = !{ let worker = (self.demoGameRunnable).clone(); let running = worker.as_ref().expect("null startup worker").try_borrow_mut().map(|mut worker| worker.isRunning()).unwrap_or(true); running }; java_value }) && { let canvas = (self.gameCanvas).clone(); let ready = canvas.as_ref().expect("null game canvas").try_borrow_mut().is_ok_and(|mut canvas| canvas.isInitialized()); ready };
    }
    

    // throws Exception
    pub fn processGame(&mut self) {
        crate::Runnable::run(&mut *jcall!(self.gameRunnable));
        if ({ let java_value = !jcall!(self.specialAnimationInterface).isComplete(); java_value }) && { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::isReadyForStateChange(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            jcall!(self.specialAnimationInterface).nextFrame();
        }
        if ({ let java_value = jcall!(self.timeDelayHelper).isTimeTNT(); java_value }) && { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::isReadyForStateChange(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::demoStateChange(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        } else {
            { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::process(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    pub fn run(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START_RUNNABLE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            let mut openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>> = OpenGLFeatureFactory::getInstance();
            jcall!(progressCanvas).addNormalPortion(50, String::from("Demo Thread"));
            { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::setCurrentThread(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (true,); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::setRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            if { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::getInstance()).LOAD_ONDEMAND.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
                crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endOnReference((progressCanvas).clone());
            } else {
                jcall!(progressCanvas).addNormalPortion(50, String::from("Demo Thread Running"));
            }
            { let java_receiver = self.fullScreenUtil.clone(); let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), { let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).initOnRun(java_arguments.0, java_arguments.1); };
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::initMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::initPostPaint(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::updateDemoState(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            if jcall!(features).isDefault(({ let java_field = jcall!(openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
                while ({ let java_value = match (&self.gameCanvas, &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) || !jcall!(self.gameCanvas).isInitialized() {
                    jcall!(self.loopTimeHelper).setStartTimeTNT();
                    { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::processGame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                    { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::processLoopSleep(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                }
                let mut demoGameRunnable: Option<Rc<RefCell<DemoGameRunnable>>> = DemoGameRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
                let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
                jcall!(currentDisplayableFactory).setRunnable(demoGameRunnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>));
                jcall!(currentDisplayableFactory).setMyCanvas(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
                jcall!(OpenGLThreadUtil::getInstance()).onResume();
            }
            if ({ let java_value = jcall!(features).isDefault(({ let java_field = jcall!(openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || J2MEUtil::isHTML() {
                let mut demoGameRunnable: Option<Rc<RefCell<DemoGameRunnable>>> = DemoGameRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
                let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
                jcall!(currentDisplayableFactory).setRunnable(demoGameRunnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>));
                jcall!(currentDisplayableFactory).setMyCanvas(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
            } else {
                self.runCanvasLoop();
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).END_RUNNABLE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
    }
    

    // throws Exception
    pub fn runCanvasLoop(&mut self) {
        while { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::run3(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::end(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    // throws Exception
    pub fn run3(&mut self) {
        jcall!(self.loopTimeHelper).setStartTimeTNT();
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::processGame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::processLoopSleep(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn setRunning(&mut self, mut running: bool) {
        { let java_arguments = (running.clone(),); self.base.setRunning(java_arguments.0) };
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            let mut openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>> = OpenGLFeatureFactory::getInstance();
            if running {
            } else {
                if (({ let java_value = jcall!(features).isDefault(({ let java_field = jcall!(openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || J2MEUtil::isHTML()) || unsafe { crate::org::allbinary::game::layer::SWTUtil::SWTUtil_isSWT.clone() } {
                    let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
                    jcall!(currentDisplayableFactory).clearRunnable();
                    { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::end(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
                }
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.SET_RUNNING.clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn end(&mut self) {
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        { let java_receiver = self.baseGameStatistics.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(DemoCanvas_BOT_GAME_STATS.with(Clone::clone).clone()).append({ let java_argument = jcall!(self.baseGameStatistics).toString(); java_argument }).append(({ let java_field = jcall!(CommonSeps::getInstance()).NEW_LINE.clone(); java_field }).clone()).toString(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
        jcall!(self.baseGameStatistics).init();
        if { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::getInstance()).LOAD_ONDEMAND.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
            jcall!(progressCanvas).start();
        }
        jcall!(self.logUtil).putF(String::from("Demo End"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::close(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!(DisplayChangeEventHandler::getInstance()).removeListener(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))));
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn::stopGameDemo(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) {
    }
    

    pub fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> {
        return ({ let java_field = jcall!(self.gameStateFactory).PLAYING_GAME_STATE.clone(); java_field }).clone();
    }
    

    pub fn getGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> {
        return self.gameCanvas.clone();
    }
    

    pub fn isDemoLoading(&mut self) -> bool {
        let mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> = self.gameCanvas.clone();
        if match (&gameCanvas, &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        } else if jcall!(gameCanvas).isInitialized() {
            return false;
        }
        return true;
    }
    

    pub fn getState(&mut self) -> i32 {
        return self.state.clone();
    }
    

    pub fn setState(&mut self, mut state: i32) {
        self.state = state.clone();
    }
    

    pub fn isHighScoreSubmitted(&mut self) -> bool {
        jcall!(self.logUtil).putF(String::from("Wow the AI got a high score!"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("isHighScoreSubmitted"));
        return false;
    }
    

    pub fn getRealHighScoresPaintable(&mut self) -> Option<Rc<RefCell<HighScoresPaintable>>> {
        return self.realHighScoresPaintable.clone();
    }
    

    pub fn setSpecialAnimationInterface(&mut self, mut specialAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>>>) {
        jcall!(specialAnimationInterface).setFrame(0);
        self.specialAnimationInterface = specialAnimationInterface.clone();
    }
    

    pub fn getSpecialAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>>> {
        return self.specialAnimationInterface.clone();
    }
    

    pub fn setPaintableInterface(&mut self, mut paintableInterface: Option<Rc<RefCell<dyn PaintableInterface>>>) {
        self.paintableInterface = paintableInterface.clone();
    }
    

    pub fn getPaintableInterface(&mut self) -> Option<Rc<RefCell<dyn PaintableInterface>>> {
        return self.paintableInterface.clone();
    }
    

    pub fn setDefaultPaintableInterface(&mut self, mut defaultPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.defaultPaintableInterface = defaultPaintableInterface.clone();
    }
    

    pub fn getDefaultPaintableInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.defaultPaintableInterface.clone();
    }
    

    pub fn getHighScoresFactoryInterface(&mut self) -> Option<Rc<RefCell<dyn HighScoresFactoryInterface>>> {
        return self.highScoresFactoryInterface.clone();
    }
    

    pub fn setMenuInputProcessor(&mut self, mut menuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>) {
        self.menuInputProcessor = menuInputProcessor.clone();
    }
    

    pub fn getMenuInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>> {
        return self.menuInputProcessor.clone();
    }
    

    pub fn getMenuForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> {
        return self.menuForm.clone();
    }
    

    pub fn setMenuForm(&mut self, mut menuForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>) {
        self.menuForm = menuForm.clone();
    }
    

    pub fn isInitialized(&mut self) -> bool {
        return self.initialized.clone();
    }
    

    pub fn getOverlayPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.overlayPaintable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>);
    }
    

    pub fn setBasicGameDemoPaintable(&mut self, mut basicGameDemoPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>>) {
        self.basicGameDemoPaintable = basicGameDemoPaintable.clone();
    }
    

    pub fn getBasicGameDemoPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>> {
        return self.basicGameDemoPaintable.clone();
    }
    

    pub fn setTempWait(&mut self, mut tempWait: i32) {
        self.tempWait = tempWait.clone();
    }
    

    pub fn getTempWait(&mut self) -> i32 {
        return self.tempWait.clone();
    }
    

    pub fn isSingleThread(&mut self) -> bool {
        return jcall!(OpenGLFeatureUtil::getInstance()).isAnyThreed() || unsafe { crate::org::allbinary::game::layer::SWTUtil::SWTUtil_isSWT.clone() };
    }
    

    pub fn isRunningInAnotherThread(&mut self) -> bool {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        let mut openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>> = OpenGLFeatureFactory::getInstance();
        if jcall!(features).isDefault(({ let java_field = jcall!(openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            return true;
        } else {
            return { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    pub fn getGameInitializationInterfaceFactoryInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>> {
        return self.gameInitializationInterfaceFactoryInterface.clone();
    }
    

    pub fn getType(&mut self) -> i32 {
        return DemoCanvas_TYPE.with(Clone::clone).clone();
    }
    

    pub fn getTitle(&mut self) -> String {
        return self.base.getTitle();
    }
    

    pub fn isPaused(&mut self) -> bool {
        return self.base.isPaused();
    }
    

    // throws Exception
    pub fn createOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        PreLogUtil::put(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).START.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), String::from("create"));
        jcall!(sharedReceiver).as_DemoCanvas_mut().highScoresPaintable = NullPaintable::getInstance();
        let mut randomLevel: i32 = jcall!(sharedReceiver).getNextRandom();
        jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas = { let assigned = (jcall!(sharedReceiver).createRunnable(randomLevel.clone())).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")); assigned };
        jcall!(sharedReceiver).as_DemoCanvas_mut().basicColor = { let assigned = jcall!({ let receiver = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).getLayerManager(); receiver }).getForegroundBasicColor(); assigned };
        jcall!({ let receiver = jcall!(sharedReceiver).getRealHighScoresPaintable(); receiver }).setBasicColorP(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().basicColor.clone(); java_field }).clone());
        jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).setGameCanvasStartListener(sharedReceiver.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::DemoPaintableInterface::DemoPaintableInterface>>));
        let mut gameInfo: Option<Rc<RefCell<GameInfo>>> = jcall!({ let receiver = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).getLayerManager(); receiver }).getGameInfo();
        jcall!({ let receiver = jcall!(sharedReceiver).getHighScoresFactoryInterface(); receiver }).fetchHighScores(gameInfo.clone(), ({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().highScoresHelper.clone(); java_field }).clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
    }
    

    // throws Exception
    pub fn startOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        let mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> = ({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field }).clone();
        PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(String::from("Game Thread in DemoCanvas: ")).append({ let java_argument = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().stringUtil.clone(); java_field })).toString(crate::java::lang::JavaSelf::java_box_reference(gameCanvas.clone())); java_argument }).toString(); java_argument }, crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).START.clone(); java_field }).clone());
        jcall!(sharedReceiver).as_DemoCanvas_mut().canvasThread = { let assigned = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().threadFactoryUtil.clone(); java_field })).getInstanceGameCanvasRunnable(gameCanvas.clone().map(|_java_reference| -> Rc<RefCell<dyn GameCanvasRunnableInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") })); assigned };
        jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).setThread(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().canvasThread.clone(); java_field }).clone());
        jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().threadFactoryUtil.clone(); java_field })).start(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().canvasThread.clone(); java_field }).clone());
        if ({ let java_value = jcall!(sharedReceiver).getWait(); java_value }) == ({ let java_field = jcall!(NullWaitGameRunnable::NullWaitGameRunnable::getInstance()).as_GameRunnable_mut().WAIT.clone(); java_field }) {
            { let java_receiver = sharedReceiver.clone(); let java_arguments = ({ let java_argument = jcall!(sharedReceiver).getTempWait(); java_argument },); jcall!(java_receiver).setWait(java_arguments.0); };
        }
    }
    

    // throws Exception
    pub fn processOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        jcall!(sharedReceiver).as_DemoCanvas_mut().base.process();
        jcall!({ let receiver = jcall!(sharedReceiver).getMenuInputProcessor(); receiver }).processInputList();
        jcall!(sharedReceiver).preDemoProcess();
        if ({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().state.clone(); java_field }) == 0 {
            let mut indexedAnimationBehavior: Option<Rc<RefCell<IndexedAnimationBehavior>>> = ((jcall!({ let receiver = jcall!(sharedReceiver).getSpecialAnimationInterface(); receiver }).getAnimationBehavior()).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<IndexedAnimationBehavior>() }, "ClassCastException: not a IndexedAnimationBehavior"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<IndexedAnimationBehavior>) } }));
            if ({ let java_field = jcall!(indexedAnimationBehavior).loopIndex.clone(); java_field }) < 1 {
                jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().timeDelayHelper.clone(); java_field })).setStartTimeTNT();
            }
            let mut demoGameMidlet: Option<Rc<RefCell<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>>> = (jcall!(sharedReceiver).getCustomCommandListener()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::midlet::DemoGameMidlet::DemoGameMidletDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            if ({ let java_value = !match (&({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field }), &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && { let canvas = (({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).clone(); let over = canvas.as_ref().expect("null game canvas").try_borrow_mut().is_ok_and(|mut game| game.isGameOver()); over } {
                Self::stopGameDemoOnReference(sharedReceiver.clone());
                let mut randomLevel: i32 = jcall!(sharedReceiver).getNextRandom();
                let mut gameInfo: Option<Rc<RefCell<GameInfo>>> = jcall!({ let receiver = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).getLayerManager(); receiver }).getGameInfo();
                jcall!(gameInfo).setCurrentLevel(randomLevel.clone());
                jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).setGameOver(false);
                Self::startOnReference(sharedReceiver.clone());
            } else if ({ let java_value = match (&({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field }), &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && jcall!(demoGameMidlet).isReady() {
                if !jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().demoGameRunnable.clone(); java_field })).isRunning() {
                    Self::startDemoGameOnReference(sharedReceiver.clone());
                    jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().demoGameRunnable.clone(); java_field })).setRunning(true);
                    let mut thread: Option<Rc<RefCell<Thread>>> = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().threadFactoryUtil.clone(); java_field })).getInstanceForRunnable(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().demoGameRunnable.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>));
                    jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().demoGameRunnable.clone(); java_field })).setThread(thread.clone());
                    jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().threadFactoryUtil.clone(); java_field })).start(thread.clone());
                }
            }
        }
    }
    

    // throws Exception
    pub fn startDemoGameOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        DemoCanvasProgressUtil::DemoCanvasProgressUtil::showProgress(sharedReceiver.clone());
    }
    

    // throws Exception
    pub fn stopGameDemoOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        if !match (&({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field }), &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().logUtil.clone(); java_field })).putF(String::from("Set Running False"), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), String::from("stopGameDemo"));
            jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).setRunning(false);
        }
        crate::org::allbinary::thread::ThreadUtil::ThreadUtil::join_reference(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().canvasThread.clone(); java_field }).clone());
    }
    

    // throws Exception
    pub fn processGameOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        crate::Runnable::run(&mut *jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameRunnable.clone(); java_field })));
        if ({ let java_value = !jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().specialAnimationInterface.clone(); java_field })).isComplete(); java_value }) && jcall!(sharedReceiver).isReadyForStateChange() {
            jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().specialAnimationInterface.clone(); java_field })).nextFrame();
        }
        if ({ let java_value = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().timeDelayHelper.clone(); java_field })).isTimeTNT(); java_value }) && jcall!(sharedReceiver).isReadyForStateChange() {
            jcall!(sharedReceiver).demoStateChange();
        } else {
            Self::processOnReference(sharedReceiver.clone());
        }
    }
    

    pub fn runOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().logUtil.clone(); java_field })).putF(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).START_RUNNABLE.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone());
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            let mut openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>> = OpenGLFeatureFactory::getInstance();
            jcall!(progressCanvas).addNormalPortion(50, String::from("Demo Thread"));
            jcall!(sharedReceiver).setCurrentThread();
            jcall!(sharedReceiver).setRunning(true);
            if { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::getInstance()).LOAD_ONDEMAND.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
                crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endOnReference((progressCanvas).clone());
            } else {
                jcall!(progressCanvas).addNormalPortion(50, String::from("Demo Thread Running"));
            }
            { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().fullScreenUtil.clone(); java_field }).clone(); let java_arguments = (sharedReceiver.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>), { let java_argument = jcall!(sharedReceiver).getCustomCommandListener(); java_argument },); jcall!(java_receiver).initOnRun(java_arguments.0, java_arguments.1); };
            jcall!(sharedReceiver).initMenu();
            jcall!(sharedReceiver).initPostPaint();
            jcall!(sharedReceiver).updateDemoState();
            if jcall!(features).isDefault(({ let java_field = jcall!(openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
                while ({ let java_value = match (&({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field }), &NullGameCanvas::NullGameCanvas::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) || !jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().gameCanvas.clone(); java_field })).isInitialized() {
                    jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().loopTimeHelper.clone(); java_field })).setStartTimeTNT();
                    Self::processGameOnReference(sharedReceiver.clone());
                    crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::processLoopSleepOnReference(sharedReceiver.clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
                }
                let mut demoGameRunnable: Option<Rc<RefCell<DemoGameRunnable>>> = DemoGameRunnable::new(sharedReceiver.clone());
                let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
                jcall!(currentDisplayableFactory).setRunnable(demoGameRunnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>));
                jcall!(currentDisplayableFactory).setMyCanvas(sharedReceiver.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
                jcall!(OpenGLThreadUtil::getInstance()).onResume();
            }
            if ({ let java_value = jcall!(features).isDefault(({ let java_field = jcall!(openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || J2MEUtil::isHTML() {
                let mut demoGameRunnable: Option<Rc<RefCell<DemoGameRunnable>>> = DemoGameRunnable::new(sharedReceiver.clone());
                let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
                jcall!(currentDisplayableFactory).setRunnable(demoGameRunnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>));
                jcall!(currentDisplayableFactory).setMyCanvas(sharedReceiver.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            } else {
                Self::runCanvasLoopOnReference(sharedReceiver.clone());
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().logUtil.clone(); java_field })).put(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
        jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().logUtil.clone(); java_field })).putF(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).END_RUNNABLE.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone());
    }
    

    // throws Exception
    pub fn runCanvasLoopOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        while jcall!(sharedReceiver).isRunning() {
            Self::run3OnReference(sharedReceiver.clone());
        }
        jcall!(sharedReceiver).end();
    }
    

    // throws Exception
    pub fn run3OnReference(mut sharedReceiver: Option<Rc<RefCell<dyn DemoCanvasDyn>>>) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_DemoCanvas_mut().loopTimeHelper.clone(); java_field })).setStartTimeTNT();
        Self::processGameOnReference(sharedReceiver.clone());
        crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::processLoopSleepOnReference(sharedReceiver.clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameCanvasRunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameCanvasRunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn MenuListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn MenuListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn DisplayChangeEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn DisplayChangeEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn DemoPaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn DemoPaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::event::DisplayChangeEventListener::DisplayChangeEventListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " DemoCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " DemoCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " DemoCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " DemoCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " DemoCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: RunnableCanvas::default_struct(),
            basicColorFactory: None,
            myCommandsFactory: None,
            gameAdStateFactory: None,
            gameInputStrings: None,
            gameStateFactory: None,
            threadFactoryUtil: None,
            formUtil: None,
            fullscreenPaintable: None,
            basicGameDemoPaintable: None,
            specialAnimationInterface: None,
            paintedSpecialAnimationInterface: None,
            fullScreenUtil: None,
            gameCanvas: None,
            highScoresHelper: None,
            realHighScoresPaintable: None,
            highScoresPaintable: None,
            state: 0,
            canvasThread: None,
            timeDelayHelper: None,
            basicColor: None,
            abeClientInformation: None,
            highScoresFactoryInterface: None,
            menuInputProcessor: None,
            menuForm: None,
            gameInitializationInterfaceFactoryInterface: None,
            initialized: false,
            demoGameRunnable: None,
            defaultPaintableInterface: None,
            paintableInterface: None,
            overlayPaintable: None,
            progressPaintable: None,
            tempWait: 0,
            inputToGameKeyMapping: None,
            gameRunnable: None,
            isSingleKeyRepeatableProcessing: false,
            NONE: None,
            gameKeyEventFactory: None,
            lastKeyNotMapped: 0,
            SET_STATE: String::new(),
            baseGameStatistics: None,
        }
    }
}
impl std::ops::Deref for DemoCanvas {
    type Target = RunnableCanvas;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DemoCanvas {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait DemoCanvasDyn: crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn + crate::org::allbinary::game::displayable::canvas::DemoPaintableInterface::DemoPaintableInterface {
    fn as_DemoCanvas(&self) -> &DemoCanvas;
    fn as_DemoCanvas_mut(&mut self) -> &mut DemoCanvas;
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { DemoCanvas::onEvent(self.as_DemoCanvas_mut(), eventObject) }
    fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) { DemoCanvas::onDisplayChangeEvent(self.as_DemoCanvas_mut(), displayChangeEvent) }
    fn getCustomCommands(&mut self) -> Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> { DemoCanvas::getCustomCommands(self.as_DemoCanvas_mut()) }
    fn initPostPaint(&mut self) { DemoCanvas::initPostPaint(self.as_DemoCanvas_mut()) }
    fn mediaInit(&mut self) { DemoCanvas::mediaInit(self.as_DemoCanvas_mut()) }
    fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) { DemoCanvas::itemStateChanged(self.as_DemoCanvas_mut(), item) }
    fn initMenu(&mut self) { DemoCanvas::initMenu(self.as_DemoCanvas_mut()) }
    fn open(&mut self) { DemoCanvas::open(self.as_DemoCanvas_mut()) }
    fn close(&mut self) { DemoCanvas::close(self.as_DemoCanvas_mut()) }
    fn getSourceId(&mut self) -> i32 { DemoCanvas::getSourceId(self.as_DemoCanvas_mut()) }
    fn addGameKeyEvent(&mut self, mut keyCode: i32, mut repeated: bool) { DemoCanvas::addGameKeyEvent(self.as_DemoCanvas_mut(), keyCode, repeated) }
    fn removeGameKeyEvent(&mut self, mut keyCode: i32, mut repeated: bool) { DemoCanvas::removeGameKeyEvent(self.as_DemoCanvas_mut(), keyCode, repeated) }
    fn isGameOver(&mut self) -> bool { DemoCanvas::isGameOver(self.as_DemoCanvas_mut()) }
    fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) { DemoCanvas::setLoadStateHashtable(self.as_DemoCanvas_mut(), hashtable) }
    fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { DemoCanvas::getLoadStateHashtable(self.as_DemoCanvas_mut()) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { DemoCanvas::getCurrentStateHashtable(self.as_DemoCanvas_mut()) }
    fn setHighScoreSubmitted(&mut self, mut isNotUsed: bool) { DemoCanvas::setHighScoreSubmitted(self.as_DemoCanvas_mut(), isNotUsed) }
    fn processGameOver(&mut self) { DemoCanvas::processGameOver(self.as_DemoCanvas_mut()) }
    fn demoStateChange(&mut self) { DemoCanvas::demoStateChange(self.as_DemoCanvas_mut()) }
    fn updateDemoState(&mut self) { DemoCanvas::updateDemoState(self.as_DemoCanvas_mut()) }
    fn getNextRandom(&mut self) -> i32 { DemoCanvas::getNextRandom(self.as_DemoCanvas_mut()) }
    fn createGameLayerManager(&mut self, mut randomValue: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> { DemoCanvas::createGameLayerManager(self.as_DemoCanvas_mut(), randomValue) }
    fn createRunnable(&mut self, mut randomLevel: i32) -> Option<Rc<RefCell<dyn GameCanvasRunnableInterface>>> { DemoCanvas::createRunnable(self.as_DemoCanvas_mut(), randomLevel) }
    fn create(&mut self) { DemoCanvas::create(self.as_DemoCanvas_mut()) }
    fn start(&mut self) { DemoCanvas::start(self.as_DemoCanvas_mut()) }
    fn preDemoProcess(&mut self) { DemoCanvas::preDemoProcess(self.as_DemoCanvas_mut()) }
    fn startDemoGame(&mut self) { DemoCanvas::startDemoGame(self.as_DemoCanvas_mut()) }
    fn stopGameDemo(&mut self) { DemoCanvas::stopGameDemo(self.as_DemoCanvas_mut()) }
    fn isReadyForStateChange(&mut self) -> bool { DemoCanvas::isReadyForStateChange(self.as_DemoCanvas_mut()) }
    fn processGame(&mut self) { DemoCanvas::processGame(self.as_DemoCanvas_mut()) }
    fn run3(&mut self) { DemoCanvas::run3(self.as_DemoCanvas_mut()) }
    fn end(&mut self) { DemoCanvas::end(self.as_DemoCanvas_mut()) }
    fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) { DemoCanvas::setGameState(self.as_DemoCanvas_mut(), gameState) }
    fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> { DemoCanvas::getGameState(self.as_DemoCanvas_mut()) }
    fn getGameCanvasRunnableInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> { DemoCanvas::getGameCanvasRunnableInterface(self.as_DemoCanvas_mut()) }
    fn isDemoLoading(&mut self) -> bool { DemoCanvas::isDemoLoading(self.as_DemoCanvas_mut()) }
    fn getState(&mut self) -> i32 { DemoCanvas::getState(self.as_DemoCanvas_mut()) }
    fn setState(&mut self, mut state: i32) { DemoCanvas::setState(self.as_DemoCanvas_mut(), state) }
    fn isHighScoreSubmitted(&mut self) -> bool { DemoCanvas::isHighScoreSubmitted(self.as_DemoCanvas_mut()) }
    fn getRealHighScoresPaintable(&mut self) -> Option<Rc<RefCell<HighScoresPaintable>>> { DemoCanvas::getRealHighScoresPaintable(self.as_DemoCanvas_mut()) }
    fn setSpecialAnimationInterface(&mut self, mut specialAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>>>) { DemoCanvas::setSpecialAnimationInterface(self.as_DemoCanvas_mut(), specialAnimationInterface) }
    fn getSpecialAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::special::SpecialAnimation::SpecialAnimationDyn>>> { DemoCanvas::getSpecialAnimationInterface(self.as_DemoCanvas_mut()) }
    fn setPaintableInterface(&mut self, mut paintableInterface: Option<Rc<RefCell<dyn PaintableInterface>>>) { DemoCanvas::setPaintableInterface(self.as_DemoCanvas_mut(), paintableInterface) }
    fn getPaintableInterface(&mut self) -> Option<Rc<RefCell<dyn PaintableInterface>>> { DemoCanvas::getPaintableInterface(self.as_DemoCanvas_mut()) }
    fn setDefaultPaintableInterface(&mut self, mut defaultPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { DemoCanvas::setDefaultPaintableInterface(self.as_DemoCanvas_mut(), defaultPaintableInterface) }
    fn getDefaultPaintableInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { DemoCanvas::getDefaultPaintableInterface(self.as_DemoCanvas_mut()) }
    fn getHighScoresFactoryInterface(&mut self) -> Option<Rc<RefCell<dyn HighScoresFactoryInterface>>> { DemoCanvas::getHighScoresFactoryInterface(self.as_DemoCanvas_mut()) }
    fn setMenuInputProcessor(&mut self, mut menuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>) { DemoCanvas::setMenuInputProcessor(self.as_DemoCanvas_mut(), menuInputProcessor) }
    fn getMenuInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>> { DemoCanvas::getMenuInputProcessor(self.as_DemoCanvas_mut()) }
    fn getMenuForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> { DemoCanvas::getMenuForm(self.as_DemoCanvas_mut()) }
    fn setMenuForm(&mut self, mut menuForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>) { DemoCanvas::setMenuForm(self.as_DemoCanvas_mut(), menuForm) }
    fn isInitialized(&mut self) -> bool { DemoCanvas::isInitialized(self.as_DemoCanvas_mut()) }
    fn getOverlayPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { DemoCanvas::getOverlayPaintable(self.as_DemoCanvas_mut()) }
    fn setBasicGameDemoPaintable(&mut self, mut basicGameDemoPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>>) { DemoCanvas::setBasicGameDemoPaintable(self.as_DemoCanvas_mut(), basicGameDemoPaintable) }
    fn getBasicGameDemoPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>> { DemoCanvas::getBasicGameDemoPaintable(self.as_DemoCanvas_mut()) }
    fn setTempWait(&mut self, mut tempWait: i32) { DemoCanvas::setTempWait(self.as_DemoCanvas_mut(), tempWait) }
    fn getTempWait(&mut self) -> i32 { DemoCanvas::getTempWait(self.as_DemoCanvas_mut()) }
    fn isRunningInAnotherThread(&mut self) -> bool { DemoCanvas::isRunningInAnotherThread(self.as_DemoCanvas_mut()) }
    fn getGameInitializationInterfaceFactoryInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>> { DemoCanvas::getGameInitializationInterfaceFactoryInterface(self.as_DemoCanvas_mut()) }
}
impl DemoCanvasDyn for DemoCanvas {
    fn as_DemoCanvas(&self) -> &DemoCanvas { self }
    fn as_DemoCanvas_mut(&mut self) -> &mut DemoCanvas { self }
}

impl crate::javax::microedition::lcdui::Canvas::CanvasDyn for DemoCanvas {
    fn as_Canvas(&self) -> &crate::javax::microedition::lcdui::Canvas::Canvas { &self.base.base.base }
    fn as_Canvas_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Canvas::Canvas { &mut self.base.base.base }
}
impl crate::javax::microedition::lcdui::Displayable::DisplayableDyn for DemoCanvas {
    fn as_Displayable(&self) -> &crate::javax::microedition::lcdui::Displayable::Displayable { &self.base.base.base.base }
    fn as_Displayable_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Displayable::Displayable { &mut self.base.base.base.base }
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getTitle(&mut self) -> String { Self::getTitle(self) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn hideNotify(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::hideNotify(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn keyPressed(&mut self, mut keyCode: i32) { Self::keyPressed(self, keyCode) }
    fn keyRepeated(&mut self, mut keyCode: i32) { Self::keyRepeated(self, keyCode) }
    fn keyReleased(&mut self, mut keyCode: i32) { Self::keyReleased(self, keyCode) }
    fn pointerPressed(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerPressed(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn pointerReleased(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerReleased(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn pointerDragged(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerDragged(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn repaint(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn repaint4(&mut self, p1: i32, p2: i32, p3: i32, p4: i32) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint4(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self), p1, p2, p3, p4) }
    fn sizeChanged2(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::sizeChanged2(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn showNotify(&mut self) { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::showNotify(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self)) }
    fn setFullScreenMode(&mut self, p1: bool) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setFullScreenMode(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getTypeAsInt(&mut self) -> i32 { crate::javax::microedition::lcdui::Canvas::Canvas::getTypeAsInt(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
}
impl crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn for DemoCanvas {
    fn as_RunnableCanvas(&self) -> &crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas { &self.base }
    fn as_RunnableCanvas_mut(&mut self) -> &mut crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas { &mut self.base }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
    fn setRunning(&mut self, mut running: bool) { Self::setRunning(self, running) }
    fn isPausable(&mut self) -> bool { Self::isPausable(self) }
    fn isSingleThread(&mut self) -> bool { Self::isSingleThread(self) }
    fn run(&mut self) { Self::run(self) }
    fn getType(&mut self) -> i32 { Self::getType(self) }
}
impl crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn for DemoCanvas {
    fn as_MyCanvas(&self) -> &crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &self.base.base }
    fn as_MyCanvas_mut(&mut self) -> &mut crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &mut self.base.base }
    fn isPaused(&mut self) -> bool { Self::isPaused(self) }
    fn pause(&mut self) { Self::pause(self) }
    fn unPause(&mut self) { Self::unPause(self) }
    fn process(&mut self) { Self::process(self) }
    fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { Self::keyPressedByDevice(self, keyCode, deviceId) }
    fn keyRepeatedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { Self::keyRepeatedByDevice(self, keyCode, deviceId) }
    fn keyReleasedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { Self::keyReleasedByDevice(self, keyCode, deviceId) }
}
impl crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface for DemoCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
}
impl crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface for DemoCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeAllCommands(&mut self) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeAllCommands(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
}


