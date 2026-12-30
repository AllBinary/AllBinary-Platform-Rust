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
use crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroup;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Item::Item;
use crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener;
use crate::org::allbinary::AndroidUtil::AndroidUtil;
use crate::org::allbinary::J2MEUtil::J2MEUtil;
use crate::org::allbinary::business::advertisement::GameAdStateFactory::GameAdStateFactory;
use crate::org::allbinary::canvas::BaseGameStatistics::BaseGameStatistics;
use crate::org::allbinary::canvas::GameStatisticsFactory::GameStatisticsFactory;
use crate::org::allbinary::canvas::Processor::Processor;
use crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas;
use crate::org::allbinary::debug::DebugFactory::DebugFactory;
use crate::org::allbinary::debug::NoDebug::NoDebug;
use crate::org::allbinary::game::GameAdState::GameAdState;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::game::GameStrings::GameStrings;
use crate::org::allbinary::game::GameTypeFactory::GameTypeFactory;
use crate::org::allbinary::game::Intermission::Intermission;
use crate::org::allbinary::game::IntermissionCompositeInterface::IntermissionCompositeInterface;
use crate::org::allbinary::game::IntermissionEnableListenerInterface::IntermissionEnableListenerInterface;
use crate::org::allbinary::game::IntermissionInterface::IntermissionInterface;
use crate::org::allbinary::game::PlayerTypesFactory::PlayerTypesFactory;
use crate::org::allbinary::game::commands::GameCommandsFactory::GameCommandsFactory;
use crate::org::allbinary::game::configuration::InGameFeatures::InGameFeatures;
use crate::org::allbinary::game::configuration::InGameOptionsForm::InGameOptionsForm;
use crate::org::allbinary::game::configuration::event::ChangedGameFeatureListener::ChangedGameFeatureListener;
use crate::org::allbinary::game::configuration::event::GameInitializedEvent::GameInitializedEvent;
use crate::org::allbinary::game::configuration::event::GameInitializedEventHandler::GameInitializedEventHandler;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::GameFeatureFactory::GameFeatureFactory;
use crate::org::allbinary::game::configuration::feature::GameFeatureUtil::GameFeatureUtil;
use crate::org::allbinary::game::configuration::feature::InputFeatureFactory::InputFeatureFactory;
use crate::org::allbinary::game::configuration::feature::MainFeatureFactory::MainFeatureFactory;
use crate::org::allbinary::game::configuration::feature::SensorFeatureFactory::SensorFeatureFactory;
use crate::org::allbinary::game::configuration::feature::TouchFeatureFactory::TouchFeatureFactory;
use crate::org::allbinary::game::displayable::GameLevelDisplayChangeEventListenersFactory::GameLevelDisplayChangeEventListenersFactory;
use crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactory;
use crate::org::allbinary::game::init::GameInitializationUtil::GameInitializationUtil;
use crate::org::allbinary::game::input::GameInputStrings::GameInputStrings;
use crate::org::allbinary::game::input::InputProcessor::InputProcessor;
use crate::org::allbinary::game::input::NoPlayerGameInput::NoPlayerGameInput;
use crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput;
use crate::org::allbinary::game::input::event::GameKeyEventHandler::GameKeyEventHandler;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::SWTUtil::SWTUtil;
use crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintable;
use crate::org::allbinary::game::paint::ColorFillPaintableFactory::ColorFillPaintableFactory;
use crate::org::allbinary::game::resource::ResourceLoadingLevel::ResourceLoadingLevel;
use crate::org::allbinary::game::resource::ResourceLoadingLevelFactory::ResourceLoadingLevelFactory;
use crate::org::allbinary::game::score::HighScore::HighScore;
use crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;
use crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface;
use crate::org::allbinary::game::score::HighScoresPaintable::HighScoresPaintable;
use crate::org::allbinary::game::score::NullHighScoresSingletonFactory::NullHighScoresSingletonFactory;
use crate::org::allbinary::game::score::displayable::HighScoreTextBox::HighScoreTextBox;
use crate::org::allbinary::game::state::GameState::GameState;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;
use crate::org::allbinary::graphics::GraphicsStrings::GraphicsStrings;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::ScreenCapture::ScreenCapture;
use crate::org::allbinary::graphics::ScreenCaptureFactory::ScreenCaptureFactory;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtil;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::displayable::GameTickDisplayInfoSingleton::GameTickDisplayInfoSingleton;
use crate::org::allbinary::graphics::displayable::command::MyCommandsFactory::MyCommandsFactory;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEvent::DisplayChangeEvent;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEventHandler::DisplayChangeEventHandler;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEventListener::DisplayChangeEventListener;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor;
use crate::org::allbinary::graphics::form::CommandCurrentSelectionFormFactory::CommandCurrentSelectionFormFactory;
use crate::org::allbinary::graphics::form::FormPaintable::FormPaintable;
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
use crate::org::allbinary::graphics::paint::NullInitUpdatePaintable::NullInitUpdatePaintable;
use crate::org::allbinary::graphics::paint::NullPaintable::NullPaintable;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface;
use crate::org::allbinary::image::opengles::OpenGLImageSpecificFactory::OpenGLImageSpecificFactory;
use crate::org::allbinary::input::gyro::SensorGameUpdateProcessor::SensorGameUpdateProcessor;
use crate::org::allbinary::input::gyro::SingleSensorGameUpdateProcessor::SingleSensorGameUpdateProcessor;
use crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInput;
use crate::org::allbinary::input::motion::button::NoButtonsTouchInputFactory::NoButtonsTouchInputFactory;
use crate::org::allbinary::input::motion::button::TouchButtonFactory::TouchButtonFactory;
use crate::org::allbinary::input::motion::button::TouchButtonsPaintableFactory::TouchButtonsPaintableFactory;
use crate::org::allbinary::input::motion::button::TouchScreenFactory::TouchScreenFactory;
use crate::org::allbinary::input::motion::gesture::observer::BasicMotionGesturesHandler::BasicMotionGesturesHandler;
use crate::org::allbinary::logic::ABSystemWrapper::ABSystemWrapper;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::system::os::OperatingSystemFactory::OperatingSystemFactory;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::media::audio::AllBinaryMediaManager::AllBinaryMediaManager;
use crate::org::allbinary::media::audio::PlayerQueue::PlayerQueue;
use crate::org::allbinary::media::audio::PrimaryPlayerQueueFactory::PrimaryPlayerQueueFactory;
use crate::org::allbinary::media::audio::SecondaryPlayerQueueFactory::SecondaryPlayerQueueFactory;
use crate::org::allbinary::media::audio::SelectSound::SelectSound;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::thread::SecondaryThreadPool::SecondaryThreadPool;
use crate::org::allbinary::time::GameTickTimeDelayHelper::GameTickTimeDelayHelper;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;
use super::AllBinaryGameCanvasInterface::AllBinaryGameCanvasInterface;
use super::GameCanvasRunnableInterface::GameCanvasRunnableInterface;
use super::MenuListener::MenuListener;
use super::PopupMenuInterface::PopupMenuInterface;
use super::GameCanvasRunnable::GameCanvasRunnable;
use super::GameCanvasPauseRunnable::GameCanvasPauseRunnable;
use super::FormUtil::FormUtil;
use super::MyFormUtil::MyFormUtil;
use super::EndGameInfo::EndGameInfo;
use super::BasicMenuInputProcessor::BasicMenuInputProcessor;
use super::DemoGameBehavior::DemoGameBehavior;
use super::BaseMenuBehavior::BaseMenuBehavior;
use super::BasicPopupMenuPaintable::BasicPopupMenuPaintable;
use super::PopupMenuInputProcessor::PopupMenuInputProcessor;
use super::GameLimitedCommandTextItemArrayFactory::GameLimitedCommandTextItemArrayFactory;
use super::PopupCommandFormInputProcessor::PopupCommandFormInputProcessor;
use super::GameProcessor::GameProcessor;
use super::CheatGameInputProcessor::CheatGameInputProcessor;
use super::EndGameProcessor::EndGameProcessor;
use super::StartIntermissionProcessor::StartIntermissionProcessor;
use super::EndGamePaintable::EndGamePaintable;
use super::DemoPaintableInterface::DemoPaintableInterface;
use super::GameCanvasInputProcessor::GameCanvasInputProcessor;
use super::FormInputProcessor::FormInputProcessor;
use super::SaveHighScoreRunnable::SaveHighScoreRunnable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryGameCanvas {
    pub base: RunnableCanvas,
    pub basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>>,
    pub basicSetColorUtil: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtilDyn>>>,
    pub touchFeatureFactory: Option<Rc<RefCell<TouchFeatureFactory>>>,
    pub openGLFeatureFactory: Option<Rc<RefCell<OpenGLFeatureFactory>>>,
    pub touchButtonFactory: Option<Rc<RefCell<TouchButtonFactory>>>,
    pub gameAdStateFactory: Option<Rc<RefCell<GameAdStateFactory>>>,
    pub gameStrings: Option<Rc<RefCell<GameStrings>>>,
    pub gameInputStrings: Option<Rc<RefCell<GameInputStrings>>>,
    pub gameStateFactory: Option<Rc<RefCell<GameStateFactory>>>,
    pub gameTickTimeDelayHelper: Option<Rc<RefCell<GameTickTimeDelayHelper>>>,
    pub gameTickDisplayInfoSingleton: Option<Rc<RefCell<GameTickDisplayInfoSingleton>>>,
    pub gameRunnable: Option<Rc<RefCell<GameCanvasRunnable>>>,
    pub gamePauseRunnable: Option<Rc<RefCell<GameCanvasPauseRunnable>>>,
    pub formUtil: Option<Rc<RefCell<FormUtil>>>,
    pub myFormUtil: Option<Rc<RefCell<MyFormUtil>>>,
    pub updateMyFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub myFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub gameSpecificPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub sensorGameUpdateProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::input::gyro::SensorGameUpdateProcessor::SensorGameUpdateProcessorDyn>>>,
    pub endGameInfo: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::EndGameInfo::EndGameInfoDyn>>>,
    pub startIntermissionInterface: Option<Rc<RefCell<dyn IntermissionInterface>>>,
    pub endLevelIntermissionInterface: Option<Rc<RefCell<dyn IntermissionInterface>>>,
    pub gameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>,
    pub gameState: Option<Rc<RefCell<GameState>>>,
    pub gameOver: bool,
    pub initialized: bool,
    pub gameStateTimeHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub highScoresHelper: Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>,
    pub highScoreSubmitted: bool,
    pub realHighScoresPaintable: Option<Rc<RefCell<HighScoresPaintable>>>,
    pub highScoresPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub localPlayerGameInputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub isCheating: bool,
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub isSingleKeyRepeatableProcessing: bool,
    pub gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>,
    pub touchButtonsPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub touchPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub cheatProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>,
    pub gameInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub endGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub realEndGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub startIntermissionProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub realStartIntermissionProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub endGamePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub endGameStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub nonBotPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub intermissionPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub startIntermissionPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>>,
    pub mainStateProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub processGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>,
    pub highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>,
    pub startLevel: i32,
    pub mainMenuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>,
    pub popupMenuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>,
    pub menuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>,
    pub menuForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>,
    pub formPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub openMenuPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub menuPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub currentTouchInputFactory: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>>,
    pub colorFillPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn>>>,
    pub baseGameStatistics: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::BaseGameStatistics::BaseGameStatisticsDyn>>>,
    pub primaryPlayerQueue: Option<Rc<RefCell<PlayerQueue>>>,
    pub secondaryPlayerQueue: Option<Rc<RefCell<PlayerQueue>>>,
    pub BUILD_GAME: String,
    pub gameTypeFactory: Option<Rc<RefCell<GameTypeFactory>>>,
    pub screenCapture: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::ScreenCapture::ScreenCaptureDyn>>>,
    pub basicMotionGesturesHandler: Option<Rc<RefCell<BasicMotionGesturesHandler>>>,
    pub gameKeyEventHandler: Option<Rc<RefCell<GameKeyEventHandler>>>,
    pub gameBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::DemoGameBehavior::DemoGameBehaviorDyn>>>,
    pub menuBehavior: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BaseMenuBehavior::BaseMenuBehaviorDyn>>>,
    pub progressPaintable: Option<Rc<RefCell<dyn PaintableInterface>>>,
    pub fontHeightP: i32,
    pub gameCanvasStartListener: Option<Rc<RefCell<dyn DemoPaintableInterface>>>,
    pub rawGameInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>>,
    pub rawInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>>,
    pub inputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>>,
    pub YIELD_SLEEP: i64,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryGameCanvas
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryGameCanvas {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicColorFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicSetColorUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.touchFeatureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLFeatureFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.touchButtonFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameAdStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInputStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickTimeDelayHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickDisplayInfoSingleton, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameRunnable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gamePauseRunnable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.formUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myFormUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.updateMyFontProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myFontProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameSpecificPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.sensorGameUpdateProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.endGameInfo, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.startIntermissionInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.endLevelIntermissionInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameLayerManager, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameState, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStateTimeHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.realHighScoresPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.localPlayerGameInputList, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInitializationInterfaceFactoryInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.touchButtonsPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.touchPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.cheatProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInputProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.endGameProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.realEndGameProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.startIntermissionProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.realStartIntermissionProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.endGamePaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.endGameStatePaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.nonBotPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.intermissionPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.startIntermissionPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.mainStateProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.processGameProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoresFactoryInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.mainMenuInputProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.popupMenuInputProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.menuInputProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.menuForm, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.formPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openMenuPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.menuPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.currentTouchInputFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.colorFillPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.baseGameStatistics, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.primaryPlayerQueue, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.secondaryPlayerQueue, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTypeFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.screenCapture, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicMotionGesturesHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEventHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameBehavior, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.menuBehavior, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.progressPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameCanvasStartListener, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rawGameInputProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rawInputProcessor, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.inputProcessor, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicColorFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicSetColorUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.touchFeatureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLFeatureFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.touchButtonFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameAdStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInputStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickTimeDelayHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickDisplayInfoSingleton);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameRunnable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gamePauseRunnable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.formUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myFormUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.updateMyFontProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myFontProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameSpecificPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.sensorGameUpdateProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.endGameInfo);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.startIntermissionInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.endLevelIntermissionInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameLayerManager);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameState);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStateTimeHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.realHighScoresPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.localPlayerGameInputList);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInitializationInterfaceFactoryInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.touchButtonsPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.touchPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.cheatProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInputProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.endGameProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.realEndGameProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.startIntermissionProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.realStartIntermissionProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.endGamePaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.endGameStatePaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.nonBotPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.intermissionPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.startIntermissionPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.mainStateProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.processGameProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoresFactoryInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.mainMenuInputProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.popupMenuInputProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.menuInputProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.menuForm);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.formPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openMenuPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.menuPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.currentTouchInputFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.colorFillPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.baseGameStatistics);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.primaryPlayerQueue);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.secondaryPlayerQueue);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTypeFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.screenCapture);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicMotionGesturesHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEventHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameBehavior);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.menuBehavior);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.progressPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameCanvasStartListener);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rawGameInputProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rawInputProcessor);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.inputProcessor);
    }
}

pub static AllBinaryGameCanvas_id: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 0);
pub static AllBinaryGameCanvas_TYPE: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 2);
impl AllBinaryGameCanvasInterface for AllBinaryGameCanvas {
    fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> { Self::getLayerManager(self) }
}
impl crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface for AllBinaryGameCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
}
impl GameCanvasRunnableInterface for AllBinaryGameCanvas {
    fn getTitle(&mut self) -> String { Self::getTitle(self) }
    fn isInitialized(&mut self) -> bool { Self::isInitialized(self) }
    fn isPaused(&mut self) -> bool { Self::isPaused(self) }
    fn unPause(&mut self) { Self::unPause(self) }
    fn pause(&mut self) { Self::pause(self) }
    fn isHighScoreSubmitted(&mut self) -> bool { Self::isHighScoreSubmitted(self) }
    fn setHighScoreSubmitted(&mut self, mut highScoreSubmitted: bool) { Self::setHighScoreSubmitted(self, highScoreSubmitted) }
    fn processGameOver(&mut self) { Self::processGameOver(self) }
    fn isGameOver(&mut self) -> bool { Self::isGameOver(self) }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getCurrentStateHashtable(self) }
    fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { Self::getLoadStateHashtable(self) }
    fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) { Self::setLoadStateHashtable(self, hashtable) }
    fn getType(&mut self) -> i32 { Self::getType(self) }
}
impl crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener for AllBinaryGameCanvas {
    fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) { Self::itemStateChanged(self, item) }
}
impl crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface for AllBinaryGameCanvas {
    fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) { Self::setGameState(self, gameState) }
    fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> { Self::getGameState(self) }
}
impl PaintableInterface for AllBinaryGameCanvas {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}
impl crate::org::allbinary::thread::RunnableInterface::RunnableInterface for AllBinaryGameCanvas {
    fn isRunning(&mut self) -> bool { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::isRunning(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self)) }
    fn setRunning(&mut self, mut running: bool) { Self::setRunning(self, running) }
    fn setThread(&mut self, p1: Option<Rc<RefCell<crate::java::lang::Thread::Thread>>>) { crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::setThread(crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::as_RunnableCanvas_mut(self), p1) }
}
impl crate::Runnable for AllBinaryGameCanvas {
    fn run(&mut self) { Self::run(self) }
}
impl MenuListener for AllBinaryGameCanvas {
    fn open(&mut self) { Self::open(self) }
    fn close(&mut self) { Self::close(self) }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for AllBinaryGameCanvas {
    fn getSourceId(&mut self) -> i32 { Self::getSourceId(self) }
}
impl IntermissionCompositeInterface for AllBinaryGameCanvas {
    fn getStartIntermissionInterface(&mut self) -> Option<Rc<RefCell<dyn IntermissionInterface>>> { Self::getStartIntermissionInterface(self) }
    fn getEndLevelIntermissionInterface(&mut self) -> Option<Rc<RefCell<dyn IntermissionInterface>>> { Self::getEndLevelIntermissionInterface(self) }
}
impl IntermissionEnableListenerInterface for AllBinaryGameCanvas {
    fn notifyIntermission(&mut self, mut enable: bool) { Self::notifyIntermission(self, enable) }
}
impl PopupMenuInterface for AllBinaryGameCanvas {
    fn popupMenu(&mut self) { Self::popupMenu(self) }
    fn closeMenu(&mut self) { Self::closeMenu(self) }
    fn toggleMenu(&mut self) { Self::toggleMenu(self) }
}
impl DisplayChangeEventListener for AllBinaryGameCanvas {
    fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) { Self::onDisplayChangeEvent(self, displayChangeEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for AllBinaryGameCanvas {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}
impl UpdateMyFontInterface for AllBinaryGameCanvas {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}

impl AllBinaryGameCanvas {
    pub fn thread_target(target: Option<Rc<RefCell<dyn crate::Runnable>>>) -> Option<Rc<RefCell<dyn crate::Runnable>>> {
        struct CanvasThread(Rc<RefCell<dyn AllBinaryGameCanvasDyn>>);
        impl crate::Runnable for CanvasThread {
            fn run(&mut self) { AllBinaryGameCanvas::runOnReference(Some(self.0.clone())); }
        }
        if let Some(canvas) = crate::java::lang::JavaSelf::java_interface_cast::<dyn AllBinaryGameCanvasDyn, _>(&target) {
            Some(Rc::new(RefCell::new(CanvasThread(canvas))))
        } else { target }
    }

    

    pub fn new_struct(mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut gameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>, mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>, mut buffered: bool) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(commandListener, gameLayerManager, highScoresFactoryInterface, gameInitializationInterfaceFactoryInterface, buffered);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut gameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>, mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>, mut buffered: bool) {
        let this: &mut Self = self;
    this.base.init_struct(commandListener.clone(), { let java_argument = ({ let java_field = jcall!(CanvasStrings::getInstance()).EMPTY_CHILD_NAME_LIST.clone(); java_field }).clone(); java_argument }, true);
        this.basicColorFactory = BasicColorFactory::getInstance();
        this.basicSetColorUtil = BasicColorSetUtil::getInstance();
        this.touchFeatureFactory = TouchFeatureFactory::getInstance();
        this.openGLFeatureFactory = OpenGLFeatureFactory::getInstance();
        this.touchButtonFactory = TouchButtonFactory::getInstance();
        this.gameAdStateFactory = GameAdStateFactory::getInstance();
        this.gameStrings = GameStrings::getInstance();
        this.gameInputStrings = GameInputStrings::getInstance();
        this.gameStateFactory = GameStateFactory::getInstance();
        this.gameTickTimeDelayHelper = GameTickTimeDelayHelperFactory::getInstance();
        this.gameTickDisplayInfoSingleton = GameTickDisplayInfoSingleton::getInstance();
        this.gameRunnable = GameCanvasRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
        this.gamePauseRunnable = GameCanvasPauseRunnable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
        this.formUtil = FormUtil::getInstance();
        this.myFormUtil = MyFormUtil::getInstance();
        this.updateMyFontProcessor = UpdateMyFontProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>);
        this.myFontProcessor = this.updateMyFontProcessor.clone();
        this.gameSpecificPaintable = NullPaintable::getInstance();
        this.sensorGameUpdateProcessor = SingleSensorGameUpdateProcessor::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::gyro::SensorGameUpdateProcessor::SensorGameUpdateProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::gyro::SensorGameUpdateProcessor::SensorGameUpdateProcessorDyn>>);
        this.endGameInfo = EndGameInfo::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::EndGameInfo::EndGameInfoDyn>>);
        this.startIntermissionInterface = Intermission::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::IntermissionInterface::IntermissionInterface>>).map(|reference| reference as Rc<RefCell<dyn IntermissionInterface>>);
        this.endLevelIntermissionInterface = Intermission::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::IntermissionInterface::IntermissionInterface>>).map(|reference| reference as Rc<RefCell<dyn IntermissionInterface>>);
        this.gameLayerManager = AllBinaryGameLayerManager::getNullInstance();
        this.gameState = ({ let java_field = jcall!(this.gameStateFactory).NO_GAME_STATE.clone(); java_field }).clone();
        this.gameStateTimeHelper = TimeDelayHelper::new(0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.realHighScoresPaintable = HighScoresPaintable::new();
        this.highScoresPaintable = NullPaintable::getInstance();
        this.localPlayerGameInputList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.hashtable = ({ let java_field = jcall!(this.stdUtil).NULL_TABLE.clone(); java_field }).clone();
        this.gameInitializationInterfaceFactoryInterface = unsafe { crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactory_NULL_BASE_BUILD_GMAE_INITIALIZER_FACTORY.clone() }.clone();
        this.touchButtonsPaintable = NullPaintable::getInstance();
        this.touchPaintable = NullPaintable::getInstance();
        this.cheatProcessor = NoPlayerGameInput::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>);
        this.gameInputProcessor = Processor::getInstance();
        this.endGameProcessor = Processor::getInstance();
        this.realEndGameProcessor = Processor::getInstance();
        this.startIntermissionProcessor = Processor::getInstance();
        this.realStartIntermissionProcessor = Processor::getInstance();
        this.endGamePaintable = NullPaintable::getInstance();
        this.endGameStatePaintable = NullPaintable::getInstance();
        this.nonBotPaintable = NullPaintable::getInstance();
        this.intermissionPaintable = NullPaintable::getInstance();
        this.startIntermissionPaintable = NullInitUpdatePaintable::getInstance();
        this.mainStateProcessor = Processor::getInstance();
        this.processGameProcessor = Processor::getInstance();
        this.mainMenuInputProcessor = NoMenuInputProcessor::NoMenuInputProcessor::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>);
        this.popupMenuInputProcessor = NoMenuInputProcessor::NoMenuInputProcessor::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>);
        this.menuInputProcessor = NoMenuInputProcessor::NoMenuInputProcessor::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>);
        this.menuForm = ScrollSelectionForm::getNullScrollSelectionForm();
        this.formPaintable = NullPaintable::getInstance();
        this.openMenuPaintable = NullPaintable::getInstance();
        this.menuPaintable = NullPaintable::getInstance();
        this.currentTouchInputFactory = NoButtonsTouchInputFactory::getInstance();
        this.colorFillPaintable = jcall!(ColorFillPaintableFactory::getInstance()).getInstance2(({ let java_field = jcall!(this.basicColorFactory).BLACK.clone(); java_field }).clone(), true);
        this.baseGameStatistics = GameStatisticsFactory::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::BaseGameStatistics::BaseGameStatisticsDyn>>);
        this.primaryPlayerQueue = PrimaryPlayerQueueFactory::getInstance();
        this.secondaryPlayerQueue = SecondaryPlayerQueueFactory::getInstance();
        this.BUILD_GAME = String::from("buildGame");
        this.gameTypeFactory = GameTypeFactory::getInstance();
        this.screenCapture = ScreenCaptureFactory::getInstance();
        this.basicMotionGesturesHandler = BasicMotionGesturesHandler::getInstance();
        this.gameKeyEventHandler = GameKeyEventHandler::getInstance();
        this.progressPaintable = ProgressCanvasFactory::getLazyInstance();
        this.gameCanvasStartListener = crate::org::allbinary::game::displayable::canvas::NullDemoPaintable::NullDemoPaintable_NULL_DEMO_PAINTABLE.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::DemoPaintableInterface::DemoPaintableInterface>>);
        this.rawGameInputProcessor = GameCanvasInputProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>);
        this.rawInputProcessor = FormInputProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>);
        this.inputProcessor = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getRawGameInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        this.YIELD_SLEEP = 100_i64;
        // super(...) is in the struct literal above
        this.highScoresHelper = { let java_value = ({ use crate::org::allbinary::game::score::NoHighScoresFactory::NoHighScoresFactory; let receiver = (highScoresFactoryInterface).clone(); let factory = NoHighScoresFactory::getInstance(); if matches!((&receiver,&factory),(Some(lhs),Some(rhs)) if std::ptr::addr_eq(Rc::as_ptr(lhs),Rc::as_ptr(rhs))) { NoHighScoresFactory::createHighScoresHelperOnReference(factory) } else { jcall!(receiver).createHighScoresHelper() } }).clone(); java_value };
        this.gameInitializationInterfaceFactoryInterface = gameInitializationInterfaceFactoryInterface.clone();
        { let java_arguments = (gameLayerManager.clone(), buffered.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::init(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0, java_arguments.1) };
        this.highScoresFactoryInterface = highScoresFactoryInterface.clone();
        if ({ let java_value = match (&jcall!({ let receiver = jcall!(this.gameLayerManager).getGameInfo(); receiver }).getGameType(), &({ let java_field = jcall!(this.gameTypeFactory).BOT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) || match (&jcall!({ let receiver = jcall!(this.gameLayerManager).getGameInfo(); receiver }).getGameType(), &({ let java_field = jcall!(this.gameTypeFactory).NONE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            this.gameBehavior = { let java_value = (DemoGameBehavior::getInstance()).clone(); java_value };
            this.menuBehavior = { let java_value = (BaseMenuBehavior::getInstance()).clone(); java_value };
        } else {
            this.gameBehavior = { let java_value = (BaseGameBehavior::BaseGameBehavior::getInstance()).clone(); java_value };
            this.menuBehavior = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getInGameMenuBehavior(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        }
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::initPopupMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::initMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::initSpecialPaint(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        jcall!(DisplayChangeEventHandler::getInstance()).addListenerInterface(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))));
    }

    pub fn new(mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut gameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>, mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut gameInitializationInterfaceFactoryInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::init::BasicBuildGameInitializerFactory::BasicBuildGameInitializerFactoryDyn>>>, mut buffered: bool) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(commandListener, gameLayerManager, highScoresFactoryInterface, gameInitializationInterfaceFactoryInterface, buffered);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.canvasStrings).FD_WIDTH.clone(); java_field }).clone()).appendint(MyFontProcessor::defaultCharWidth(font.clone())).append(({ let java_field = jcall!(self.canvasStrings).FD_HEIGHT.clone(); java_field }).clone()).appendint({ let java_argument = crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.canvasStrings).UPDATE_MEASUREMENT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            self.fontHeightP = { let java_value = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone())).clone(); java_value };
            jcall!(self.myFormUtil).updateMeasurement(graphics.clone());
            let mut popupMenuRectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(self.myFormUtil).getPopupMenuRectangle();
            let mut basicPopupMenuPaintable: Option<Rc<RefCell<BasicPopupMenuPaintable>>> = (({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getOpenMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<BasicPopupMenuPaintable>() }, "ClassCastException: not a BasicPopupMenuPaintable"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<BasicPopupMenuPaintable>) } }));
            jcall!(basicPopupMenuPaintable).init(popupMenuRectangle.clone());
            if !match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getPopupMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &({ let java_value = NoMenuInputProcessor::NoMenuInputProcessor::getInstance(); java_value })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                let mut popupMenuInputProcessor: Option<Rc<RefCell<PopupMenuInputProcessor>>> = (({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getPopupMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<PopupMenuInputProcessor>() }, "ClassCastException: not a PopupMenuInputProcessor"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<PopupMenuInputProcessor>) } }));
                jcall!(popupMenuInputProcessor).init(popupMenuRectangle.clone());
            }
            self.myFontProcessor = { let java_value = (MyFontProcessor::getInstance()).clone(); java_value };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.canvasStrings).ON_DISPLAY_CHANGE_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getInGameMenuBehavior(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BaseMenuBehavior::BaseMenuBehaviorDyn>>> {
        return InGameMenuBehavior::InGameMenuBehavior::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BaseMenuBehavior::BaseMenuBehaviorDyn>>);
    }
    

    pub fn setCurrentThread(&mut self) {
        if J2MEUtil::isHTML() {
            self.base.setCurrentThreadFake();
        } else {
            self.base.setCurrentThread();
        }
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone()).append({ let java_argument = jcall!(DisplayInfoSingleton::getInstance()).toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.canvasStrings).UPDATE_MEASUREMENT.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            self.myFontProcessor = self.updateMyFontProcessor.clone();
            { let behavior = self.menuBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::InGameMenuBehavior::InGameMenuBehavior>() { self.updateMenuFromEvent(displayChangeEvent.clone()); } else { jcall!(behavior).onDisplayChangeEvent(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), displayChangeEvent.clone()); } };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.canvasStrings).ON_DISPLAY_CHANGE_EVENT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn updateMenuFromEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) {
        let mut formType: Option<Rc<RefCell<FormType>>> = jcall!(FormTypeFactory::getInstance()).getFormType();
        let mut rectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(self.formUtil).createFormRectangle();
        jcall!(self.menuForm).init(rectangle.clone(), formType.clone());
        if !match (&self.currentTouchInputFactory, &NoButtonsTouchInputFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_receiver = self.touchButtonFactory.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::isPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(self.currentTouchInputFactory).getList(); java_argument },); jcall!(java_receiver).toggle(java_arguments.0, java_arguments.1); };
        }
        self.myFontProcessor = self.updateMyFontProcessor.clone();
    }
    

    // throws Exception
    pub fn processSleep(&mut self) {
        self.base.processSleep();
        if AllBinaryMediaManager::update() {
            if !jcall!(self.primaryPlayerQueue).process() {
                jcall!(self.secondaryPlayerQueue).process();
            }
        }
        if jcall!(self.menuInputProcessor).processInputList() != -1 {
            { let helper = self.runnableCanvasRefreshHelper.clone(); if std::any::Any::type_id(&*jcall!(helper)) == std::any::TypeId::of::<crate::org::allbinary::canvas::RunnableCanvasRefreshHelper::RunnableCanvasRefreshHelper>() { self.repaint(); } else { jcall!(helper).process(); } };
        }
    }
    

    // throws Exception
    pub fn initPopupMenu(&mut self) {
        if match (&self.popupMenuInputProcessor, &NoMenuInputProcessor::NoMenuInputProcessor::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            let mut popupMenuRectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(self.myFormUtil).getPopupMenuRectangle();
            if jcall!(features).isFeature(({ let java_field = jcall!(self.touchFeatureFactory).TOUCH_ENABLED.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
                { let java_arguments = (BasicPopupMenuPaintable::new(popupMenuRectangle.clone(), { let java_argument = jcall!(self.gameLayerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(self.gameLayerManager).getForegroundBasicColor(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setOpenMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
                { let java_arguments = (PopupMenuInputProcessor::new(BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>), -1, crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), popupMenuRectangle.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setPopupMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            }
        } else {
        }
    }
    

    pub fn initMenu(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let behavior = self.menuBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::InGameMenuBehavior::InGameMenuBehavior>() { self.initMenu2(); } else { jcall!(behavior).initMenu(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("initMenu"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn initMenu2(&mut self) {
        { let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>::closeMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut formType: Option<Rc<RefCell<FormType>>> = jcall!(FormTypeFactory::getInstance()).getFormType();
        let mut gameLimitedCommandTextItemArrayFactory: Option<Rc<RefCell<GameLimitedCommandTextItemArrayFactory>>> = GameLimitedCommandTextItemArrayFactory::getInstance();
        let mut commandTextItemArrayFactory: Option<Rc<RefCell<CommandTextItemArrayFactory>>> = jcall!(gameLimitedCommandTextItemArrayFactory).getCommandTextItemArrayFactory();
        let mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>> = { let java_receiver = commandTextItemArrayFactory.clone(); let java_arguments = ({ let java_argument = crate::java::lang::JavaSelf::java_box_reference({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCommandStack(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }); java_argument }, { let java_argument = jcall!(self.gameLayerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(self.gameLayerManager).getForegroundBasicColor(); java_argument },); let java_result = jcall!(java_receiver).getInstance(java_arguments.0, java_arguments.1, java_arguments.2); java_result };
        let mut rectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(self.formUtil).createFormRectangle();
        { let java_arguments = ({ let java_argument = CommandCurrentSelectionFormFactory::getInstance({ let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, items.clone(), rectangle.clone(), formType.clone(), 25, false, { let java_argument = jcall!(self.gameLayerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(self.gameLayerManager).getForegroundBasicColor(); java_argument }); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setMenuForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut scrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getMenuForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if jcall!(features).isFeature(({ let java_field = jcall!(self.touchFeatureFactory).TOUCH_ENABLED.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            self.mainMenuInputProcessor = PopupCommandFormInputProcessor::new(BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>), -1, crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), scrollSelectionForm.clone(), { let java_argument = ({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getPopupMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<PopupMenuInputProcessor>() }, "ClassCastException: not a PopupMenuInputProcessor"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<PopupMenuInputProcessor>) } }); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>);
        } else {
        }
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getPopupMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        if !match (&scrollSelectionForm, &ScrollSelectionFormNoneFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (FormPaintable::new(scrollSelectionForm.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>)).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setFormPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
        }
        { let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>::closeMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn updateMenu(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let behavior = self.menuBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::InGameMenuBehavior::InGameMenuBehavior>() { self.initMenu2(); } else { jcall!(behavior).updateMenu(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("initMenu"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn updateMenu2(&mut self) {
        let mut scrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getMenuForm(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!(scrollSelectionForm).deleteAll();
        let mut gameLimitedCommandTextItemArrayFactory: Option<Rc<RefCell<GameLimitedCommandTextItemArrayFactory>>> = GameLimitedCommandTextItemArrayFactory::getInstance();
        let mut commandTextItemArrayFactory: Option<Rc<RefCell<CommandTextItemArrayFactory>>> = jcall!(gameLimitedCommandTextItemArrayFactory).getCommandTextItemArrayFactory();
        let mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>> = { let java_receiver = commandTextItemArrayFactory.clone(); let java_arguments = ({ let java_argument = crate::java::lang::JavaSelf::java_box_reference({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCommandStack(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }); java_argument }, { let java_argument = jcall!(self.gameLayerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(self.gameLayerManager).getForegroundBasicColor(); java_argument },); let java_result = jcall!(java_receiver).getInstance(java_arguments.0, java_arguments.1, java_arguments.2); java_result };
        let mut size: i32 = (items.len() as i32).clone();
        for index in (0..size) {
            jcall!(scrollSelectionForm).append(items[(index) as usize].clone());
        }
        let mut formType: Option<Rc<RefCell<FormType>>> = jcall!(FormTypeFactory::getInstance()).getFormType();
        let mut rectangle: Option<Rc<RefCell<Rectangle>>> = jcall!(self.formUtil).createFormRectangle();
        jcall!(scrollSelectionForm).init(rectangle.clone(), formType.clone());
    }
    

    // synchronized
    pub fn pause(&mut self) {
        jcall!(self.gameBehavior).pause(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
        { let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>::closeMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        self.base.pause();
        { let java_receiver = self.touchButtonFactory.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::isPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance(); java_argument },); jcall!(java_receiver).toggle(java_arguments.0, java_arguments.1); };
        jcall!(self.tsUtil).gc();
    }
    

    // synchronized
    pub fn unPause(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).UNPAUSE.clone(); java_field }).clone());
        { let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>::closeMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!(self.tsUtil).gc();
        self.base.unPause();
        { let java_receiver = self.touchButtonFactory.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::isPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance(); java_argument },); jcall!(java_receiver).toggle(java_arguments.0, java_arguments.1); };
        jcall!(self.gameBehavior).unPause(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
    }
    

    pub fn isPausable(&mut self) -> bool {
        if match (&jcall!(CurrentDisplayableFactory::getInstance()).getUsedRunnable(), &NullWaitGameRunnable::NullWaitGameRunnable::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        } else {
            return false;
        }
    }
    

    // throws Exception
    pub fn popupMenu(&mut self) {
        { let behavior = self.menuBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::InGameMenuBehavior::InGameMenuBehavior>() { self.popupMenu2(); } else { jcall!(behavior).popupMenu(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    // throws Exception
    pub fn popupMenu2(&mut self) {
        { let java_receiver = self.primaryPlayerQueue.clone(); let java_arguments = ({ let java_argument = SelectSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getFormPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (self.mainMenuInputProcessor.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!(self.basicMotionGesturesHandler).addListenerInterface(self.mainMenuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        jcall!(self.gameKeyEventHandler).addListener(self.mainMenuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
    }
    

    // throws Exception
    pub fn toggleMenu(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).TOGGLE_MENU.clone(); java_field }).clone());
        if match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getOpenMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::pause(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>::popupMenu(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        } else if match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getFormPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_receiver = self.primaryPlayerQueue.clone(); let java_arguments = ({ let java_argument = SelectSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
            { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::unPause(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    pub fn closeMenu(&mut self) {
        { let behavior = self.menuBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::InGameMenuBehavior::InGameMenuBehavior>() { self.closeMenu2(); } else { jcall!(behavior).closeMenu(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    pub fn closeMenu2(&mut self) {
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getOpenMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setMenuPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!(self.basicMotionGesturesHandler).removeListener(self.mainMenuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        jcall!(self.gameKeyEventHandler).removeListener(self.mainMenuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getPopupMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setMenuInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn open(&mut self) {
        jcall!(self.basicMotionGesturesHandler).addListenerInterface(self.menuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        jcall!(self.gameKeyEventHandler).addListener(self.menuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
    }
    

    pub fn close(&mut self) {
        jcall!(self.basicMotionGesturesHandler).removeListener(self.menuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        jcall!(self.gameKeyEventHandler).removeListener(self.menuInputProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        jcall!(self.primaryPlayerQueue).clear();
        jcall!(self.secondaryPlayerQueue).clear();
    }
    

    // throws Exception
    pub fn processorInit(&mut self) {
        { let java_arguments = ({ let java_argument = Processor::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setMainStateProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setProcessGameProcessorInit(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn setProcessGameProcessorInit(&mut self) {
        { let java_arguments = (GameProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setProcessGameProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn initSpecialPaint(&mut self) {
        { let behavior = self.menuBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::InGameMenuBehavior::InGameMenuBehavior>() { self.setNonBotPaintableP(crate::org::allbinary::game::displayable::canvas::GameCanvasNonBotPaintable::GameCanvasNonBotPaintable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|r| r as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>)); } else { jcall!(behavior).initSpecialPaint(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    // throws Exception
    pub fn init(&mut self, mut gameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>, mut buffered: bool) {
        jcall!(self.gameStateTimeHelper).setStartTimeTNT();
        { let java_arguments = (false,); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setHighScoreSubmitted(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (gameLayerManager.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        if !buffered {
            let mut BUFF_MESSAGE: String = String::from("XXX Not Buffering Causes Concurrency Issues XXX");
            jcall!(self.logUtil).putF(BUFF_MESSAGE.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        } else {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("Buffering is disabled"))));
        }
        { let java_arguments = ({ let java_argument = Processor::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setGameInputProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(GameFeatureFactory::getInstance()).CHEATING.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
            self.isCheating = true;
            self.cheatProcessor = CheatGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>);
            jcall!(self.gameKeyEventHandler).addListener(self.cheatProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        } else {
            self.isCheating = false;
            self.cheatProcessor = { let java_value = (NoPlayerGameInput::getInstance()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>);
        }
        self.realEndGameProcessor = EndGameProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>);
        { let java_arguments = ({ let java_argument = Processor::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setEndGameProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.realStartIntermissionProcessor = StartIntermissionProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>);
        self.startIntermissionProcessor = { let java_value = (Processor::getInstance()).clone(); java_value };
        { let java_arguments = (EndGamePaintable::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setEndGameStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setEndGamePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setIntermissionPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!({ let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>::getStartIntermissionInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).setListener(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::IntermissionEnableListenerInterface::IntermissionEnableListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))));
    }
    

    pub fn notifyIntermission(&mut self, mut enable: bool) {
        if enable {
            self.startIntermissionProcessor = self.realStartIntermissionProcessor.clone();
        } else {
            self.startIntermissionProcessor = { let java_value = (Processor::getInstance()).clone(); java_value };
        }
        if enable {
            { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getStartIntermissionPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setIntermissionPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setIntermissionPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    // throws Exception
    pub fn mediaInit(&mut self) {
        ForcedLogUtil::log(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    // throws Exception
    // synchronized
    pub fn initConfigurable(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        jcall!(progressCanvas).addNormalPortion(50, String::from("Setting Configurables"));
        { let listener = self.getCustomCommandListener(); jcall!(GameInitializationUtil::getInstance()).initGameWithListener(abeClientInformation.clone(), listener, self.gameInitializationInterfaceFactoryInterface.clone()); };
        let mut gameFeatureFactory: Option<Rc<RefCell<GameFeatureFactory>>> = GameFeatureFactory::getInstance();
        let mut changedGameFeatureListener: Option<Rc<RefCell<ChangedGameFeatureListener>>> = ChangedGameFeatureListener::getInstance();
        if jcall!(changedGameFeatureListener).isChangedFeature(({ let java_field = jcall!(gameFeatureFactory).SOUND.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Sound Changing To: ")).appendboolean(jcall!(features).isFeature(({ let java_field = jcall!(gameFeatureFactory).SOUND.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>))).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("initConfigurable"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::mediaInit(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            jcall!(changedGameFeatureListener).remove(({ let java_field = jcall!(gameFeatureFactory).SOUND.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        }
        let mut sensorFeatureFactory: Option<Rc<RefCell<SensorFeatureFactory>>> = SensorFeatureFactory::getInstance();
        if ({ let java_value = ({ let java_value = jcall!(changedGameFeatureListener).isChangedFeature(({ let java_field = jcall!(sensorFeatureFactory).ORIENTATION_SENSORS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || jcall!(changedGameFeatureListener).isChangedFeature(({ let java_field = jcall!(sensorFeatureFactory).NO_ORIENTATION.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || jcall!(changedGameFeatureListener).isChangedFeature(({ let java_field = jcall!(sensorFeatureFactory).SIMULATED_ORIENTATION_SENSORS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            jcall!(changedGameFeatureListener).remove(({ let java_field = jcall!(sensorFeatureFactory).NO_ORIENTATION.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
            jcall!(changedGameFeatureListener).remove(({ let java_field = jcall!(sensorFeatureFactory).ORIENTATION_SENSORS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
            jcall!(changedGameFeatureListener).remove(({ let java_field = jcall!(sensorFeatureFactory).SIMULATED_ORIENTATION_SENSORS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        }
        let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
        { let java_arguments = (({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_GAME.clone(); java_field }).clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::loadResourceLoadingLevel(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn initApp(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        { let java_arguments = (abeClientInformation.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::initConfigurable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::processorInit(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!(self.sensorGameUpdateProcessor).process(crate::java::lang::JavaSelf::java_box_reference(self.gameLayerManager.clone()));
        jcall!(self.sensorGameUpdateProcessor).sendNotifications(crate::java::lang::JavaSelf::java_box_reference(self.gameLayerManager.clone()));
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::initTouch(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    // throws Exception
    pub fn initTouch(&mut self) {
        let mut gameInitializedEvent: Option<Rc<RefCell<GameInitializedEvent>>> = ({ let java_field = jcall!(GameInitializationUtil::getInstance()).EVENT.clone(); java_field }).clone();
        let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
        jcall!(gameInitializedEvent).setResourceLoadingLevel(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_TOUCH.clone(); java_field }).clone());
        jcall!(GameInitializedEventHandler::getInstance()).fireEvent(gameInitializedEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        jcall!(self.touchButtonFactory).defaultList();
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateTouch(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::postInitTouch(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    // throws Exception
    pub fn updateCurrentTouchInputFactory(&mut self, mut nextTouchInput: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>>) {
        if !match (&nextTouchInput, &self.currentTouchInputFactory) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.currentTouchInputFactory = nextTouchInput.clone();
            PreLogUtil::put(jcall!(self.currentTouchInputFactory).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).UDPATE_CURRENT_TOUCH_INPUT_FACTORY.clone(); java_field }).clone());
            { let java_receiver = self.touchButtonFactory.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::isPaused(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = jcall!(self.currentTouchInputFactory).getList(); java_argument },); jcall!(java_receiver).toggle(java_arguments.0, java_arguments.1); };
        }
    }
    

    // throws Exception
    pub fn updateTouch(&mut self) {
        { let behavior = self.gameBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::BaseGameBehavior::BaseGameBehavior>() { self.updateTouch2(); } else { jcall!(behavior).updateTouch(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    // throws Exception
    pub fn updateTouch2(&mut self) {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if jcall!(features).isFeature(({ let java_field = jcall!(self.touchFeatureFactory).AUTO_HIDE_SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            if ({ let java_value = jcall!({ let receiver = jcall!(self.gameLayerManager).getGameInfo(); receiver }).getCurrentLevel(); java_value }) - { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getStartLevel(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } == 1 {
                { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setTouchPaintableP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            }
        }
    }
    

    // throws Exception
    pub fn postInitTouch(&mut self) {
        { let java_arguments = ({ let java_argument = TouchButtonsPaintableFactory::getInstance({ let java_argument = jcall!(self.gameLayerManager).getForegroundBasicColor(); java_argument }); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setTouchButtonsPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateScreenButtonPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) {
        { let java_arguments = (); <dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>::removeAllCommands(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::addCommands(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (cmdListener.clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::setCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn addCommands(&mut self) {
        let mut gameCommandsFactory: Option<Rc<RefCell<GameCommandsFactory>>> = GameCommandsFactory::getInstance();
        let mut myCommandsFactory: Option<Rc<RefCell<MyCommandsFactory>>> = MyCommandsFactory::getInstance();
        if !match (&DebugFactory::getInstance(), &NoDebug::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).START_TRACE.clone(); java_field }).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
        { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).RESTART_COMMAND.clone(); java_field }).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (({ let java_field = jcall!(myCommandsFactory).PAUSE_COMMAND.clone(); java_field }).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).QUIT_COMMAND.clone(); java_field }).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut isOverScan: bool = jcall!({ let receiver = jcall!(OperatingSystemFactory::getInstance()).getOperatingSystemInstance(); receiver }).as_GenericOperatingSystem_mut().isOverScan();
        if J2MEUtil::isHTML() {
        } else if unsafe { crate::org::allbinary::game::layer::SWTUtil::SWTUtil_isSWT.clone() } {
        } else if !isOverScan {
            if ({ let java_value = jcall!(TouchScreenFactory::getInstance()).isTouch(); java_value }) && jcall!(InGameFeatures::new()).isAny() {
                { let java_arguments = (crate::org::allbinary::game::configuration::InGameOptionsForm::InGameOptionsForm_DISPLAY.with(Clone::clone).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            }
            { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).SAVE.clone(); java_field }).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_arguments = (({ let java_field = jcall!(gameCommandsFactory).DISPLAY_LOAD_FORM.clone(); java_field }).clone(),); crate::javax::microedition::lcdui::Displayable::DisplayableDyn::addCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut itemLabel: String = jcall!(item).getLabel();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonLabels).ITEM_LABEL.clone(); java_field }).clone()).append(itemLabel.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("itemStateChanged"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            if crate::java::lang::JavaSelf::java_interface_cast::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn, _>(&(item)).is_some() {
                let mut gameFeatureUtil: Option<Rc<RefCell<GameFeatureUtil>>> = GameFeatureUtil::getInstance();
                if jcall!(gameFeatureUtil).isExclusive(itemLabel.clone()) {
                    jcall!(gameFeatureUtil).updateExclusiveForChoiceGroup((item).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
                } else {
                    jcall!(gameFeatureUtil).updateMultiple((item).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::ChoiceGroup::ChoiceGroupDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
                }
            }
            jcall!(self.sensorGameUpdateProcessor).process(crate::java::lang::JavaSelf::java_box_reference(self.gameLayerManager.clone()));
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateTouch(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateScreenButtonPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            jcall!(self.sensorGameUpdateProcessor).sendNotifications(crate::java::lang::JavaSelf::java_box_reference(self.gameLayerManager.clone()));
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("itemStateChanged"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn updateScreenButtonPaintable(&mut self) {
        { use crate::org::allbinary::game::displayable::canvas::{BaseGameBehavior::BaseGameBehavior, DemoGameBehavior::DemoGameBehavior}; let behavior = (self.gameBehavior).clone(); let kind = std::any::Any::type_id(&*behavior.as_ref().expect("null game behavior").borrow()); if kind == std::any::TypeId::of::<DemoGameBehavior>() { DemoGameBehavior::update_borrowed_canvas(self); } else if kind == std::any::TypeId::of::<BaseGameBehavior>() { BaseGameBehavior::update_borrowed_canvas(self); } else { jcall!(behavior).updateScreenButtonPaintable(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    pub fn updateScreenButtonPaintable2(&mut self) {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if jcall!(features).isFeature(({ let java_field = jcall!(self.touchFeatureFactory).AUTO_HIDE_SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getTouchButtonsPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setTouchPaintableP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_arguments = ({ let java_argument = jcall!({ let receiver = jcall!(self.gameLayerManager).getGameInfo(); receiver }).getCurrentLevel(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setStartLevel(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else if jcall!(features).isFeature(({ let java_field = jcall!(self.touchFeatureFactory).SHOW_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getTouchButtonsPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setTouchPaintableP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else if jcall!(features).isFeature(({ let java_field = jcall!(self.touchFeatureFactory).HIDE_SCREEN_BUTTONS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setTouchPaintableP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setTouchPaintableP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> {
        return self.gameLayerManager.clone();
    }
    

    pub fn setLayerManager(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) {
        self.gameLayerManager = layerManager.clone();
    }
    

    // synchronized
    pub fn isGameOver(&mut self) -> bool {
        return self.gameOver.clone();
    }
    

    // synchronized
    pub fn setGameOver(&mut self, mut gameOver: bool) {
        self.gameOver = gameOver.clone();
    }
    

    // throws Exception
    pub fn processGameOver(&mut self) {
        PreLogUtil::put(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).SET_GAME_OVER.clone(); java_field }).clone());
        { let java_arguments = (true,); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setGameOver(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::removePauseCommand(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (({ let java_field = jcall!(self.gameStateFactory).SHOW_END_RESULT_GAME_STATE.clone(); java_field }).clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setGameState(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getEndGameStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setEndGamePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn isHighScoreSubmitted(&mut self) -> bool {
        return self.highScoreSubmitted.clone();
    }
    

    // throws Exception
    pub fn setHighScoreSubmitted(&mut self, mut highScoreSubmitted: bool) {
        self.highScoreSubmitted = highScoreSubmitted.clone();
        if highScoreSubmitted {
            { let java_receiver = self.highScoresHelper.clone(); let java_arguments = ({ let java_argument = NullHighScoresSingletonFactory::getInstance(); java_argument },); jcall!(java_receiver).setSelectedHighScores(java_arguments.0); };
        }
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("isHighScoreSubmitted: ")).appendboolean(highScoreSubmitted.clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setHighScoreSubmitted"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    pub fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> {
        return self.gameState.clone();
    }
    

    // throws Exception
    pub fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.gameStrings).GAME_STATE.clone(); java_field }).clone()).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(gameState.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameStrings).SET_GAME_STATE.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.gameState = gameState.clone();
        jcall!(self.gameStateTimeHelper).setStartTimeTNT();
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateEndGameProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateGameKeyEventProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let behavior = self.gameBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::BaseGameBehavior::BaseGameBehavior>() { self.updateGameState(); } else { jcall!(behavior).setGameState(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    // throws Exception
    pub fn updateGameState(&mut self) {
        let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
        { let java_receiver = gameAdState.clone(); let java_arguments = (self.gameState.clone(), { let java_argument = jcall!({ let receiver = jcall!(self.gameLayerManager).getGameInfo(); receiver }).getGameType(); java_argument },); jcall!(java_receiver).processAdState(java_arguments.0, java_arguments.1); };
        if !match (&self.gameState, &({ let java_field = jcall!(self.gameStateFactory).PLAYING_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(gameAdState).processPageAdState();
        }
    }
    

    pub fn updateGameKeyEventProcessor(&mut self) {
        if !match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getGameState(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &({ let java_field = jcall!(self.gameStateFactory).PLAYING_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || self.isCheating {
        } else {
        }
    }
    

    pub fn removeAllGameKeyInputListenersOnBuild(&mut self) {
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::removeAllGameKeyInputListeners(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn removeAllGameKeyInputListeners(&mut self) {
        { let behavior = self.gameBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::BaseGameBehavior::BaseGameBehavior>() { self.removeAllGameKeyInputListeners2(); } else { jcall!(behavior).removeAllGameKeyInputListeners(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    pub fn removeAllGameKeyInputListeners2(&mut self) {
        jcall!(self.logUtil).putF(String::from("Remove PlayerInput Listeners"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("removeAllGameKeyInputListeners"));
        for index in (0..={ let java_bound = jcall!(self.localPlayerGameInputList).size() - 1; java_bound }).rev() {
            let mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>> = { let erased = (jcall!(self.localPlayerGameInputList).get(index.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>) }) };
            { let java_arguments = (playerGameInput.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::removeKeyInputListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            jcall!(playerGameInput).removeNonAIInputGameKeyEvents();
        }
    }
    

    pub fn removeKeyInputListener(&mut self, mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>) {
        jcall!(self.gameKeyEventHandler).removeListener(playerGameInput.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
    }
    

    // throws Exception
    pub fn updateEndGameProcessor(&mut self) {
        { let behavior = self.gameBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::BaseGameBehavior::BaseGameBehavior>() { self.updateEndGameProcessor2(); } else { jcall!(behavior).updateEndGameProcessor(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    // throws Exception
    pub fn updateEndGameProcessor2(&mut self) {
        if ({ let java_value = match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getGameState(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &({ let java_field = jcall!(self.gameStateFactory).SHOW_END_RESULT_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) || match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getGameState(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &({ let java_field = jcall!(self.gameStateFactory).SHOW_HIGH_SCORE_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (self.realEndGameProcessor.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setEndGameProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            { let java_arguments = ({ let java_argument = Processor::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setEndGameProcessor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    // throws Exception
    pub fn buildGameInit(&mut self, mut isPortion: bool) {
    }
    

    // throws Exception
    pub fn cleanupGame(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).CLEANUP.clone(); java_field }).clone());
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        jcall!(progressCanvas).addNormalPortion(10, String::from("Cleaning Up"));
        jcall!(self.primaryPlayerQueue).clear();
        jcall!(self.secondaryPlayerQueue).clear();
        jcall!(GameLevelDisplayChangeEventListenersFactory::getInstance()).clear();
    }
    

    // throws Exception
    pub fn loadResourceLoadingLevel(&mut self, mut resourceLoadingLevel: Option<Rc<RefCell<ResourceLoadingLevel>>>) {
        let mut gameInitializedEvent: Option<Rc<RefCell<GameInitializedEvent>>> = ({ let java_field = jcall!(GameInitializationUtil::getInstance()).EVENT.clone(); java_field }).clone();
        jcall!(gameInitializedEvent).setResourceLoadingLevel(resourceLoadingLevel.clone());
        jcall!(GameInitializedEventHandler::getInstance()).fireEvent(gameInitializedEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
    }
    

    // throws Exception
    pub fn loadResources(&mut self, mut level: i32) {
        let mut gameInitializedEvent: Option<Rc<RefCell<GameInitializedEvent>>> = ({ let java_field = jcall!(GameInitializationUtil::getInstance()).EVENT.clone(); java_field }).clone();
        jcall!(gameInitializedEvent).setLevel(level.clone());
        jcall!(GameInitializedEventHandler::getInstance()).fireEvent(gameInitializedEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
    }
    

    // throws Exception
    pub fn updateColor(&mut self) {
    }
    

    // throws Exception
    pub fn buildGame(&mut self, mut portion: i32) {
        jcall!(self.screenCapture).endRecording();
        jcall!(self.screenCapture).startRecording();
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Generic Build"));
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::removeAllGameKeyInputListenersOnBuild(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateTouch(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("High Scores"));
        { let java_receiver = self.highScoresFactoryInterface.clone(); let java_arguments = ({ let java_argument = jcall!(self.gameLayerManager).getGameInfo(); java_argument }, self.highScoresHelper.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>>),); jcall!(java_receiver).fetchHighScores(java_arguments.0, java_arguments.1); };
        { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setHighScoresPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Finishing."));
        jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getEndGameInfoP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).update({ let java_argument = jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getGameInfo(); java_argument }, crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
        self.isSingleKeyRepeatableProcessing = { let java_value = ({ let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_REPEAT_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result }).clone(); java_value };
        { let java_arguments = (false,); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setGameOver(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Finishing.."));
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::updateColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getStartIntermissionPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).update();
        if !{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::isRunningInAnotherThread(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            return;
        }
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Finishing..."));
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isMainCanvas(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) || !{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::isInitialized(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            if { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::getInstance()).LOAD_ONDEMAND.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
                if !crate::java::lang::JavaSelf::java_is_null(&({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })) {
                    crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endOnReference((progressCanvas).clone());
                }
            } else {
                crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endOnReference((progressCanvas).clone());
            }
            { let java_arguments = (true,); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::setInitialized(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
        if match (&{ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener_NULL_COMMAND_LISTENER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.logUtil).putF(String::from("Show Game Paintable in DemoCanvas Thread"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.BUILD_GAME.clone());
            jcall!(self.gameCanvasStartListener).showGamePaintable();
        } else {
            jcall!(self.logUtil).putF(String::from("No GameCanvasStartListener"), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.BUILD_GAME.clone());
        }
        { let java_receiver = self.colorFillPaintable.clone(); let java_arguments = ({ let java_argument = jcall!(self.gameLayerManager).getBackgroundBasicColor(); java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let behavior = self.gameBehavior.clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::BaseGameBehavior::BaseGameBehavior>() { self.buildGame2(); } else { jcall!(behavior).buildGame(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))); } };
    }
    

    pub fn buildGame2(&mut self) {
        PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.gameInputStrings).ENABLE_PLAYER_GAME_INPUTS.clone(); java_field }).clone()).appendint(jcall!(self.localPlayerGameInputList).size()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.BUILD_GAME.clone());
        let mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>> = None;
        for index in (0..={ let java_bound = jcall!(self.localPlayerGameInputList).size() - 1; java_bound }).rev() {
            playerGameInput = { let java_value = ({ let erased = (jcall!(self.localPlayerGameInputList).get(index.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>) }) }).clone(); java_value };
            PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.gameInputStrings).ENABLE_PLAYER_GAME_INPUT.clone(); java_field }).clone()).append({ let java_argument = jcall!(playerGameInput).as_PlayerGameInput_mut().toString(); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.BUILD_GAME.clone());
            jcall!(playerGameInput).removeNonAIInputGameKeyEvents();
            { let java_arguments = (playerGameInput.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::addKeyInputListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn addKeyInputListener(&mut self, mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>) {
        jcall!(GameKeyEventHandler::getInstance()).addListenerForPlayer(playerGameInput.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }), { let java_argument = jcall!(playerGameInput).getPlayerInputId(); java_argument });
    }
    

    pub fn setGameCanvasStartListener(&mut self, mut gameCanvasStartListener: Option<Rc<RefCell<dyn DemoPaintableInterface>>>) {
        self.gameCanvasStartListener = gameCanvasStartListener.clone();
    }
    

    // throws Exception
    pub fn loadState(&mut self) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).LOAD.clone(); java_field }).clone());
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getLoadStateHashtable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        if !crate::java::lang::JavaSelf::java_is_null(&(hashtable)) && jcall!(hashtable).size() > 0 {
            let mut levelAsString: String = { let java_object = (jcall!(hashtable).get(crate::java_into_object(crate::java_into_object((crate::org::allbinary::game::GameInfo::GameInfo_LEVEL_NAME.with(Clone::clone)).clone())))).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() };
            let mut level: i32 = ((Some((levelAsString.clone()).trim().parse::<i32>().expect("NumberFormatException"))).unwrap() as i32);
            let mut gameInfo: Option<Rc<RefCell<GameInfo>>> = jcall!(self.gameLayerManager).getGameInfo();
            jcall!(gameInfo).setCurrentLevel(level.clone());
        }
    }
    

    // throws Exception
    pub fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonLabels).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(self.hashtable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getLoadStateHashtable"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return self.hashtable.clone();
    }
    

    pub fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(self.commonLabels).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(hashtable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setLoadStateHashtable"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.hashtable = hashtable.clone();
    }
    

    pub fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(self.stdUtil).createHashtable();
        let mut level: i32 = jcall!({ let receiver = jcall!(self.gameLayerManager).getGameInfo(); receiver }).getCurrentLevel();
        { let java_receiver = hashtable.clone(); let java_arguments = ({ let java_argument = crate::java_into_object(crate::org::allbinary::game::GameInfo::GameInfo_LEVEL_NAME.with(Clone::clone).clone()); java_argument }, crate::java_into_object((level.clone()).to_string()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("End: ")).append({ let java_argument = jcall!(self.stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(hashtable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getCurrentStateHashtable"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return hashtable.clone();
    }
    

    pub fn paintGameOver(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn draw(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.colorFillPaintable), graphics.clone());
        { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = jcall!(self.gameLayerManager).getForegroundBasicColor(); java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0, java_arguments.1); };
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.gameSpecificPaintable), graphics.clone());
    }
    

    pub fn clear(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.colorFillPaintable), graphics.clone());
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        jcall!(self.baseGameStatistics).nextRefresh();
        { let java_arguments = (graphics.clone(),); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::draw(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.menuPaintable), graphics.clone());
        jcall!(self.progressPaintable).paint(graphics.clone());
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    // throws Exception
    pub fn processEndLevelIntermissionGameState(&mut self) {
    }
    

    pub fn nonBotPaint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.endGamePaintable), graphics.clone());
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.intermissionPaintable), graphics.clone());
        { let java_arguments = (graphics.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::paintIntermission(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.touchPaintable), graphics.clone());
    }
    

    pub fn paintIntermission(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn keyPressed(&mut self, mut keyCode: i32) {
        { let java_arguments = (keyCode.clone(), 0,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::keyPressedByDevice(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyReleased(&mut self, mut keyCode: i32) {
        { let java_arguments = (keyCode.clone(), 0,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::keyReleasedByDevice(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyRepeated(&mut self, mut keyCode: i32) {
        { let java_arguments = (keyCode.clone(), 0,); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::keyRepeatedByDevice(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
    }
    

    pub fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
        jcall!(self.inputProcessor).keyPressedByDevice(keyCode.clone(), deviceId.clone());
    }
    

    pub fn keyRepeatedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
        if self.isSingleKeyRepeatableProcessing {
            jcall!(self.inputProcessor).keyPressedByDevice(keyCode.clone(), deviceId.clone());
        }
    }
    

    pub fn keyReleasedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
        jcall!(self.inputProcessor).keyReleasedByDevice(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), keyCode.clone(), deviceId.clone());
    }
    

    // throws Exception
    pub fn handleRawKey(&mut self, mut keyCode: i32, mut deviceId: i32, mut repeated: bool) {
    }
    

    pub fn endProgress(&mut self, mut isProgress: bool) -> i32 {
        let mut portion: i32 = 30;
        if isProgress && { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isMainCanvas(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            let mut myCommandsFactory: Option<Rc<RefCell<MyCommandsFactory>>> = MyCommandsFactory::getInstance();
            let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
            jcall!(progressCanvas).start();
            jcall!({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).commandAction(({ let java_field = jcall!(myCommandsFactory).SET_DISPLAYABLE.clone(); java_field }).clone(), progressCanvas.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            portion = 4;
        }
        return portion.clone();
    }
    

    // throws Exception
    pub fn processPlayingGame(&mut self) {
        jcall!(self.cheatProcessor).update();
        jcall!({ let receiver = jcall!(self.sensorGameUpdateProcessor).getInputSensor(); receiver }).update();
        jcall!(self.gameInputProcessor).process();
        crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager::processOnReference((self.gameLayerManager).clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>));
        jcall!(self.startIntermissionProcessor).process();
    }
    

    // throws Exception
    pub fn threadInit(&mut self) {
    }
    

    // throws Exception
    pub fn processGame(&mut self) {
        self.base.process();
        if AllBinaryMediaManager::update() {
            if !jcall!(self.primaryPlayerQueue).process() {
                jcall!(self.secondaryPlayerQueue).process();
            }
        }
        jcall!(self.mainStateProcessor).process();
        jcall!(self.menuInputProcessor).processInputList();
        jcall!(self.endGameProcessor).process();
        jcall!(self.baseGameStatistics).nextFrame();
    }
    

    pub fn notifyDonePainting(&mut self) {
        { // synchronized (self)
            { let receiver = (self.threadObjectUtil).clone(); let args = (crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))),); receiver.as_ref().expect("null thread utility"); crate::java::lang::ObjectMonitor::notify() };
        }
    }
    

    // throws Exception
    pub fn shouldWait(&mut self) {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if AndroidUtil::isAndroid() {
        } else if jcall!(features).isFeature(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL_2D.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
        } else {
            if jcall!(features).isDefault(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
                let mut openGLImageSpecificFactory: Option<Rc<RefCell<OpenGLImageSpecificFactory>>> = OpenGLImageSpecificFactory::getInstance();
                while ({ let java_field = jcall!(openGLImageSpecificFactory).updating.clone(); java_field }) {
                    crate::java::lang::Thread::Thread::sleep((self.YIELD_SLEEP.clone()) as i64);
                }
            }
        }
    }
    

    pub fn run(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START_RUNNABLE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
            let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
            jcall!(progressCanvas).addNormalPortion(50, String::from("Game Thread"));
            { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::setCurrentThread(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (true,); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::setRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            if match (&{ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener_NULL_COMMAND_LISTENER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                crate::java::lang::Thread::Thread::sleep((self.YIELD_SLEEP.clone()) as i64);
            }
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::shouldWait(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::threadInit(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            if match (&{ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }, &crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener_NULL_COMMAND_LISTENER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                crate::java::lang::Thread::Thread::sleep((self.YIELD_SLEEP.clone()) as i64);
            }
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::open(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
            jcall!(gameAdState).init();
            jcall!(gameAdState).setGameIsReady(true);
            jcall!(self.gameBehavior).run(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).END_RUNNABLE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn run2(&mut self) {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if ({ let java_value = jcall!(features).isDefault(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || J2MEUtil::isHTML() {
            if jcall!(features).isDefault(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
                { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL_AS_GAME_THREAD.clone(); java_field })).getName(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            }
            if J2MEUtil::isHTML() {
                { let java_receiver = self.logUtil.clone(); let java_arguments = (({ let java_field = jcall!(GraphicsStrings::getInstance()).HTML.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            }
            let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
            jcall!(currentDisplayableFactory).setRunnable(self.gameRunnable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>));
            jcall!(currentDisplayableFactory).setDisplayable(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
            jcall!(OpenGLThreadUtil::getInstance()).onResume();
        } else if jcall!(features).isDefault(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS.clone(); java_field })).getName(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            jcall!(OpenGLThreadUtil::getInstance()).onResume();
            while { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::run3(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            }
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::end(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        } else {
            jcall!(self.logUtil).putF(String::from("this thread"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).RUN.clone(); java_field }).clone());
            while { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::run3(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            }
            { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::end(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    // throws Exception
    pub fn run3(&mut self) {
        { let java_receiver = self.loopTimeHelper.clone(); let java_arguments = (jcall!(self.gameTickTimeDelayHelper).setStartTime(),); jcall!(java_receiver).setStartTime(java_arguments.0); };
        jcall!(self.gameTickDisplayInfoSingleton).update();
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::processGame(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::processLoopSleep(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn setRunning(&mut self, mut running: bool) {
        { let java_arguments = (running.clone(),); self.base.setRunning(java_arguments.0) };
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
            if running {
            } else {
                if jcall!(features).isDefault(({ let java_field = jcall!(self.openGLFeatureFactory).OPENGL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) || unsafe { crate::org::allbinary::game::layer::SWTUtil::SWTUtil_isSWT.clone() } {
                    if !match (&jcall!({ let receiver = jcall!(self.gameLayerManager).getGameInfo(); receiver }).getGameType(), &({ let java_field = jcall!(self.gameTypeFactory).BOT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
                        jcall!(currentDisplayableFactory).clearRunnable();
                    }
                    { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::end(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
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
        jcall!(self.screenCapture).endRecording();
        { let java_receiver = self.baseGameStatistics.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append({ let java_argument = jcall!(self.baseGameStatistics).toString(); java_argument }).append(({ let java_field = jcall!(CommonSeps::getInstance()).NEW_LINE.clone(); java_field }).clone()).toString(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
        jcall!(self.baseGameStatistics).init();
        jcall!(self.gameKeyEventHandler).removeListener(self.cheatProcessor.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::close(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::removeAllGameKeyInputListeners(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        { let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::endGameThread(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    // throws Exception
    pub fn endGameThread(&mut self) {
        jcall!(DisplayChangeEventHandler::getInstance()).removeListener(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))));
        jcall!(GameLevelDisplayChangeEventListenersFactory::getInstance()).clear();
        let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(self.gameAdStateFactory).getCurrentInstance();
        jcall!(gameAdState).notPlayingAdState();
    }
    

    pub fn createHighScore(&mut self, mut score: i64) -> Option<Rc<RefCell<HighScore>>> {
        let mut gameInfo: Option<Rc<RefCell<GameInfo>>> = jcall!(self.gameLayerManager).getGameInfo();
        return HighScore::new(0, String::from("NONE"), { let java_argument = GameInfo::new({ let java_argument = jcall!(gameInfo).getGameType(); java_argument }, { let java_argument = jcall!(gameInfo).getGameMode(); java_argument }, { let java_argument = ({ let java_field = jcall!(PlayerTypesFactory::getInstance()).PLAYER_TYPE_ONE.clone(); java_field }).clone(); java_argument }, 0, 0); java_argument }, score.clone());
    }
    

    // throws Exception
    pub fn setHighScore(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut name: String, mut score: i64, mut autoSubmit: bool, mut isLast: bool) {
        jcall!(self.gameBehavior).setHighScore(abeClientInformation.clone(), crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)), name.clone(), score.clone(), autoSubmit.clone(), isLast.clone());
    }
    

    // throws Exception
    pub fn setHighScore2(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut name: String, mut score: i64, mut autoSubmit: bool, mut isLast: bool) {
        let mut highScore: Option<Rc<RefCell<HighScore>>> = { let java_arguments = (score.clone(),); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::createHighScore(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut textBox: Option<Rc<RefCell<HighScoreTextBox>>> = HighScoreTextBox::new(self.highScoresFactoryInterface.clone(), self.highScoresHelper.clone(), abeClientInformation.clone(), { let java_argument = jcall!(self.gameLayerManager).getGameInfo(); java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, name.clone(), highScore.clone(), { let java_argument = jcall!(self.gameLayerManager).getBackgroundBasicColor(); java_argument }, { let java_argument = jcall!(self.gameLayerManager).getForegroundBasicColor(); java_argument });
        if isLast {
            jcall!({ let java_arguments = (); crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::getCustomCommandListener(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).commandAction(({ let java_field = jcall!(GameCommandsFactory::getInstance()).SET_MENU_DISPLAYABLE.clone(); java_field }).clone(), textBox.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
        }
        if autoSubmit {
            { let pool = (SecondaryThreadPool::getInstance()).clone(); let task = SaveHighScoreRunnable::new(isLast.clone(), textBox.clone()).map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>); let standard = { let value = pool.as_ref().expect("null thread pool").borrow(); (&*value as &dyn std::any::Any).is::<crate::org::allbinary::thread::ThreadPool::ThreadPool>() }; if standard { crate::org::allbinary::thread::ThreadPool::ThreadPool::runTaskOnReference(pool.clone(), task) } else { let result = jcall!(pool).runTask(task); result } };
        }
    }
    

    pub fn getGameStateTimeHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>> {
        return self.gameStateTimeHelper.clone();
    }
    

    pub fn setInitialized(&mut self, mut initialized: bool) {
        self.initialized = initialized.clone();
    }
    

    pub fn isInitialized(&mut self) -> bool {
        return self.initialized.clone();
    }
    

    pub fn getSourceId(&mut self) -> i32 {
        return AllBinaryGameCanvas_id.with(Clone::clone).clone();
    }
    

    pub fn setProgressPaintable(&mut self, mut paintable: Option<Rc<RefCell<dyn PaintableInterface>>>) {
        self.progressPaintable = paintable.clone();
    }
    

    pub fn getStartIntermissionInterface(&mut self) -> Option<Rc<RefCell<dyn IntermissionInterface>>> {
        return self.startIntermissionInterface.clone();
    }
    

    pub fn getEndLevelIntermissionInterface(&mut self) -> Option<Rc<RefCell<dyn IntermissionInterface>>> {
        return self.endLevelIntermissionInterface.clone();
    }
    

    pub fn setTouchPaintableP(&mut self, mut paintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.touchPaintable = paintable.clone();
    }
    

    pub fn getTouchPaintableP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.touchPaintable.clone();
    }
    

    pub fn setEndGamePaintable(&mut self, mut endGamePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.endGamePaintable = endGamePaintable.clone();
    }
    

    pub fn getEndGamePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.endGamePaintable.clone();
    }
    

    pub fn setIntermissionPaintable(&mut self, mut intermissionPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.intermissionPaintable = intermissionPaintable.clone();
    }
    

    pub fn getIntermissionPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.intermissionPaintable.clone();
    }
    

    pub fn getEndGameInfoP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::EndGameInfo::EndGameInfoDyn>>> {
        return self.endGameInfo.clone();
    }
    

    pub fn setHighScoresPaintable(&mut self, mut highScoresPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.highScoresPaintable = highScoresPaintable.clone();
    }
    

    pub fn getHighScoresPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.highScoresPaintable.clone();
    }
    

    pub fn getRealHighScoresPaintable(&mut self) -> Option<Rc<RefCell<HighScoresPaintable>>> {
        return self.realHighScoresPaintable.clone();
    }
    

    pub fn clearPlayerGameInputList(&mut self) {
        let mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>> = None;
        for index in (0..={ let java_bound = jcall!(self.localPlayerGameInputList).size() - 1; java_bound }).rev() {
            playerGameInput = { let java_value = ({ let erased = (jcall!(self.localPlayerGameInputList).get(index.clone())).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>) }) }).clone(); java_value };
            jcall!(self.gameKeyEventHandler).removeListener(playerGameInput.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
        }
        jcall!(self.localPlayerGameInputList).clear();
    }
    

    pub fn addPlayerGameInput(&mut self, mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>) {
        jcall!(self.localPlayerGameInputList).add(crate::java::lang::JavaSelf::java_box_reference(playerGameInput.clone()));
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
    

    pub fn getStartLevel(&mut self) -> i32 {
        return self.startLevel.clone();
    }
    

    pub fn setStartLevel(&mut self, mut startLevel: i32) {
        self.startLevel = startLevel.clone();
    }
    

    pub fn setTouchButtonsPaintable(&mut self, mut touchButtonsPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.touchButtonsPaintable = touchButtonsPaintable.clone();
    }
    

    pub fn getTouchButtonsPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.touchButtonsPaintable.clone();
    }
    

    pub fn setGameInputProcessor(&mut self, mut gameInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) {
        self.gameInputProcessor = gameInputProcessor.clone();
    }
    

    pub fn getGameInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> {
        return self.gameInputProcessor.clone();
    }
    

    pub fn setEndGameProcessor(&mut self, mut endGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) {
        self.endGameProcessor = endGameProcessor.clone();
    }
    

    pub fn getEndGameProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> {
        return self.endGameProcessor.clone();
    }
    

    pub fn setEndGameStatePaintable(&mut self, mut endGameStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.endGameStatePaintable = endGameStatePaintable.clone();
    }
    

    pub fn getEndGameStatePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.endGameStatePaintable.clone();
    }
    

    pub fn setNonBotPaintableP(&mut self, mut nonBotPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.nonBotPaintable = nonBotPaintable.clone();
    }
    

    pub fn getNonBotPaintableP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.nonBotPaintable.clone();
    }
    

    pub fn setStartIntermissionPaintable(&mut self, mut startIntermissionPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>>) {
        self.startIntermissionPaintable = startIntermissionPaintable.clone();
    }
    

    pub fn getStartIntermissionPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>> {
        return self.startIntermissionPaintable.clone();
    }
    

    pub fn setMainStateProcessor(&mut self, mut mainStateProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) {
        self.mainStateProcessor = mainStateProcessor.clone();
    }
    

    pub fn getMainStateProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> {
        return self.mainStateProcessor.clone();
    }
    

    pub fn setProcessGameProcessor(&mut self, mut processGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) {
        self.processGameProcessor = processGameProcessor.clone();
    }
    

    pub fn getProcessGameProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> {
        return self.processGameProcessor.clone();
    }
    

    pub fn setOpenMenuPaintable(&mut self, mut openMenuPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.openMenuPaintable = openMenuPaintable.clone();
    }
    

    pub fn getOpenMenuPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.openMenuPaintable.clone();
    }
    

    pub fn setPopupMenuInputProcessor(&mut self, mut popupMenuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>) {
        self.popupMenuInputProcessor = popupMenuInputProcessor.clone();
    }
    

    pub fn getPopupMenuInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>> {
        return self.popupMenuInputProcessor.clone();
    }
    

    pub fn getSensorGameUpdateProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::input::gyro::SensorGameUpdateProcessor::SensorGameUpdateProcessorDyn>>> {
        return self.sensorGameUpdateProcessor.clone();
    }
    

    pub fn getRawGameInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>> {
        return self.rawGameInputProcessor.clone();
    }
    

    pub fn getRawInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>> {
        return self.rawInputProcessor.clone();
    }
    

    pub fn setInputProcessor(&mut self, mut inputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>>) {
        self.inputProcessor = inputProcessor.clone();
    }
    

    pub fn getInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>> {
        return self.inputProcessor.clone();
    }
    

    pub fn setMenuPaintable(&mut self, mut menuPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.menuPaintable = menuPaintable.clone();
    }
    

    pub fn getMenuPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.menuPaintable.clone();
    }
    

    pub fn setFormPaintable(&mut self, mut formPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.formPaintable = formPaintable.clone();
    }
    

    pub fn getFormPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.formPaintable.clone();
    }
    

    pub fn setGameSpecificPaintableP(&mut self, mut gameSpecificPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.gameSpecificPaintable = gameSpecificPaintable.clone();
    }
    

    pub fn getGameSpecificPaintableP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.gameSpecificPaintable.clone();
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
            return { let java_arguments = (); crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn::isRunning(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        }
    }
    

    pub fn getType(&mut self) -> i32 {
        return AllBinaryGameCanvas_TYPE.with(Clone::clone).clone();
    }
    

    pub fn getTitle(&mut self) -> String {
        return self.base.getTitle();
    }
    

    pub fn isPaused(&mut self) -> bool {
        return self.base.isPaused();
    }
    

    // throws Exception
    pub fn buildGameInitOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>, mut isPortion: bool) {
    }
    

    // throws Exception
    pub fn threadInitOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>) {
    }
    

    // throws Exception
    pub fn initAppOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        jcall!(sharedReceiver).initConfigurable(abeClientInformation.clone());
        jcall!(sharedReceiver).processorInit();
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().sensorGameUpdateProcessor.clone(); java_field })).process(crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameLayerManager.clone(); java_field }).clone()));
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().sensorGameUpdateProcessor.clone(); java_field })).sendNotifications(crate::java::lang::JavaSelf::java_box_reference(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameLayerManager.clone(); java_field }).clone()));
        jcall!(sharedReceiver).initTouch();
    }
    

    // throws Exception
    pub fn buildGameOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>, mut portion: i32) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().screenCapture.clone(); java_field })).endRecording();
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().screenCapture.clone(); java_field })).startRecording();
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Generic Build"));
        jcall!(sharedReceiver).removeAllGameKeyInputListenersOnBuild();
        jcall!(sharedReceiver).updateTouch();
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("High Scores"));
        { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().highScoresFactoryInterface.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameLayerManager.clone(); java_field })).getGameInfo(); java_argument }, ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().highScoresHelper.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresResultsListener::HighScoresResultsListener>>),); jcall!(java_receiver).fetchHighScores(java_arguments.0, java_arguments.1); };
        { let java_receiver = sharedReceiver.clone(); let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); jcall!(java_receiver).setHighScoresPaintable(java_arguments.0); };
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Finishing."));
        jcall!({ let receiver = jcall!(sharedReceiver).getEndGameInfoP(); receiver }).update({ let java_argument = jcall!({ let receiver = jcall!(sharedReceiver).getLayerManager(); receiver }).getGameInfo(); java_argument }, sharedReceiver.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
        jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().isSingleKeyRepeatableProcessing = { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_REPEAT_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result };
        jcall!(sharedReceiver).setGameOver(false);
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Finishing.."));
        jcall!(sharedReceiver).updateColor();
        jcall!({ let receiver = jcall!(sharedReceiver).getStartIntermissionPaintable(); receiver }).update();
        if !jcall!(sharedReceiver).isRunningInAnotherThread() {
            return;
        }
        jcall!(progressCanvas).addNormalPortion(portion.clone(), String::from("Finishing..."));
        if ({ let java_value = jcall!(sharedReceiver).isMainCanvas(); java_value }) || !jcall!(sharedReceiver).isInitialized() {
            if { let java_receiver = features.clone(); let java_arguments = (({ let java_field = jcall!(MainFeatureFactory::getInstance()).LOAD_ONDEMAND.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).isFeature(java_arguments.0); java_result } {
                if !crate::java::lang::JavaSelf::java_is_null(&(jcall!(sharedReceiver).getCustomCommandListener())) {
                    crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endOnReference((progressCanvas).clone());
                }
            } else {
                crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas::endOnReference((progressCanvas).clone());
            }
            jcall!(sharedReceiver).setInitialized(true);
        }
        if match (&jcall!(sharedReceiver).getCustomCommandListener(), &crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener_NULL_COMMAND_LISTENER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field })).putF(String::from("Show Game Paintable in DemoCanvas Thread"), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().BUILD_GAME.clone(); java_field }).clone());
            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameCanvasStartListener.clone(); java_field })).showGamePaintable();
        } else {
            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field })).putF(String::from("No GameCanvasStartListener"), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().BUILD_GAME.clone(); java_field }).clone());
        }
        { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().colorFillPaintable.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameLayerManager.clone(); java_field })).getBackgroundBasicColor(); java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameBehavior.clone(); java_field })).buildGame(sharedReceiver.clone());
    }
    

    pub fn keyPressedByDeviceOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>, mut keyCode: i32, mut deviceId: i32) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().inputProcessor.clone(); java_field })).keyPressedByDevice(keyCode.clone(), deviceId.clone());
    }
    

    pub fn keyRepeatedByDeviceOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>, mut keyCode: i32, mut deviceId: i32) {
        if ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().isSingleKeyRepeatableProcessing.clone(); java_field }) {
            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().inputProcessor.clone(); java_field })).keyPressedByDevice(keyCode.clone(), deviceId.clone());
        }
    }
    

    pub fn keyReleasedByDeviceOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>, mut keyCode: i32, mut deviceId: i32) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().inputProcessor.clone(); java_field })).keyReleasedByDevice(sharedReceiver.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>), keyCode.clone(), deviceId.clone());
    }
    

    // throws Exception
    pub fn processPlayingGameOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>) {
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().cheatProcessor.clone(); java_field })).update();
        jcall!({ let receiver = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().sensorGameUpdateProcessor.clone(); java_field })).getInputSensor(); receiver }).update();
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameInputProcessor.clone(); java_field })).process();
        crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager::processOnReference((({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameLayerManager.clone(); java_field })).clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>));
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().startIntermissionProcessor.clone(); java_field })).process();
    }
    

    // throws Exception
    pub fn processGameOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>) {
        jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().base.process();
        if AllBinaryMediaManager::update() {
            if !jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().primaryPlayerQueue.clone(); java_field })).process() {
                jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().secondaryPlayerQueue.clone(); java_field })).process();
            }
        }
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().mainStateProcessor.clone(); java_field })).process();
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().menuInputProcessor.clone(); java_field })).processInputList();
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().endGameProcessor.clone(); java_field })).process();
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().baseGameStatistics.clone(); java_field })).nextFrame();
    }
    

    pub fn runOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field })).putF(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).START_RUNNABLE.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone());
            let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
            jcall!(progressCanvas).addNormalPortion(50, String::from("Game Thread"));
            jcall!(sharedReceiver).setCurrentThread();
            jcall!(sharedReceiver).setRunning(true);
            if match (&jcall!(sharedReceiver).getCustomCommandListener(), &crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener_NULL_COMMAND_LISTENER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                crate::java::lang::Thread::Thread::sleep((({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().YIELD_SLEEP.clone(); java_field }).clone()) as i64);
            }
            jcall!(sharedReceiver).shouldWait();
            { let canvas = sharedReceiver.as_ref().expect("null canvas"); let init = (unsafe { &*canvas.as_ptr() }).threadInitOnReferenceFn(); init(canvas.as_ref().as_ptr() as *mut () as usize); };
            if match (&jcall!(sharedReceiver).getCustomCommandListener(), &crate::javax::microedition::lcdui::NullCommandListener::NullCommandListener_NULL_COMMAND_LISTENER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                crate::java::lang::Thread::Thread::sleep((({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().YIELD_SLEEP.clone(); java_field }).clone()) as i64);
            }
            jcall!(sharedReceiver).open();
            let mut gameAdState: Option<Rc<RefCell<GameAdState>>> = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameAdStateFactory.clone(); java_field })).getCurrentInstance();
            jcall!(gameAdState).init();
            jcall!(gameAdState).setGameIsReady(true);
            { let behavior = (({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameBehavior.clone(); java_field })).clone(); let kind = std::any::Any::type_id(&*jcall!(behavior)); if kind == std::any::TypeId::of::<crate::org::allbinary::game::displayable::canvas::BaseGameBehavior::BaseGameBehavior>() { Self::run2OnReference(sharedReceiver.clone()); } else { jcall!(behavior).run(sharedReceiver.clone()); } };
            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field })).putF(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).END_RUNNABLE.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field })).put(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn run2OnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>) {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if ({ let java_value = jcall!(features).isDefault(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().openGLFeatureFactory.clone(); java_field })).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || J2MEUtil::isHTML() {
            if jcall!(features).isDefault(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().openGLFeatureFactory.clone(); java_field })).OPENGL_AS_GAME_THREAD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
                { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().openGLFeatureFactory.clone(); java_field })).OPENGL_AS_GAME_THREAD.clone(); java_field })).getName(); java_argument }, crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            }
            if J2MEUtil::isHTML() {
                { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field }).clone(); let java_arguments = (({ let java_field = jcall!(GraphicsStrings::getInstance()).HTML.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            }
            let mut currentDisplayableFactory: Option<Rc<RefCell<CurrentDisplayableFactory>>> = CurrentDisplayableFactory::getInstance();
            jcall!(currentDisplayableFactory).setRunnable(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameRunnable.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn>>));
            jcall!(currentDisplayableFactory).setDisplayable(sharedReceiver.clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            jcall!(OpenGLThreadUtil::getInstance()).onResume();
        } else if jcall!(features).isDefault(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().openGLFeatureFactory.clone(); java_field })).OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field }).clone(); let java_arguments = ({ let java_argument = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().openGLFeatureFactory.clone(); java_field })).OPENGL_AND_GAME_HAVE_DIFFERENT_THREADS.clone(); java_field })).getName(); java_argument }, crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            jcall!(OpenGLThreadUtil::getInstance()).onResume();
            while jcall!(sharedReceiver).isRunning() {
                Self::run3OnReference(sharedReceiver.clone());
            }
            jcall!(sharedReceiver).end();
        } else {
            jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().logUtil.clone(); java_field })).putF(String::from("this thread"), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().commonStrings.clone(); java_field })).RUN.clone(); java_field }).clone());
            while jcall!(sharedReceiver).isRunning() {
                Self::run3OnReference(sharedReceiver.clone());
            }
            jcall!(sharedReceiver).end();
        }
    }
    

    // throws Exception
    pub fn run3OnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryGameCanvasDyn>>>) {
        { let java_receiver = ({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().loopTimeHelper.clone(); java_field }).clone(); let java_arguments = (jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameTickTimeDelayHelper.clone(); java_field })).setStartTime(),); jcall!(java_receiver).setStartTime(java_arguments.0); };
        jcall!(({ let java_field = jcall!(sharedReceiver).as_AllBinaryGameCanvas_mut().gameTickDisplayInfoSingleton.clone(); java_field })).update();
        { Self::processGameOnReference(sharedReceiver.clone()); crate::org::allbinary::game::health::Health::Health::notify_after_update(None); };
        crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas::processLoopSleepOnReference(sharedReceiver.clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn AllBinaryGameCanvasInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn AllBinaryGameCanvasInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn GameCanvasRunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameCanvasRunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::ItemStateListener::ItemStateListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::state::GameStateCompositeInterface::GameStateCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn MenuListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn MenuListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn IntermissionCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn IntermissionCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn IntermissionEnableListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn IntermissionEnableListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn PopupMenuInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PopupMenuInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn DisplayChangeEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn DisplayChangeEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvasInterface::AllBinaryGameCanvasInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCanvasRunnableInterface::GameCanvasRunnableInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::event::DisplayChangeEventListener::DisplayChangeEventListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryGameCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryGameCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryGameCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryGameCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryGameCanvas RunnableCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: RunnableCanvas::default_struct(),
            basicColorFactory: None,
            basicSetColorUtil: None,
            touchFeatureFactory: None,
            openGLFeatureFactory: None,
            touchButtonFactory: None,
            gameAdStateFactory: None,
            gameStrings: None,
            gameInputStrings: None,
            gameStateFactory: None,
            gameTickTimeDelayHelper: None,
            gameTickDisplayInfoSingleton: None,
            gameRunnable: None,
            gamePauseRunnable: None,
            formUtil: None,
            myFormUtil: None,
            updateMyFontProcessor: None,
            myFontProcessor: None,
            gameSpecificPaintable: None,
            sensorGameUpdateProcessor: None,
            endGameInfo: None,
            startIntermissionInterface: None,
            endLevelIntermissionInterface: None,
            gameLayerManager: None,
            gameState: None,
            gameOver: false,
            initialized: false,
            gameStateTimeHelper: None,
            highScoresHelper: None,
            highScoreSubmitted: false,
            realHighScoresPaintable: None,
            highScoresPaintable: None,
            localPlayerGameInputList: None,
            isCheating: false,
            hashtable: None,
            isSingleKeyRepeatableProcessing: false,
            gameInitializationInterfaceFactoryInterface: None,
            touchButtonsPaintable: None,
            touchPaintable: None,
            cheatProcessor: None,
            gameInputProcessor: None,
            endGameProcessor: None,
            realEndGameProcessor: None,
            startIntermissionProcessor: None,
            realStartIntermissionProcessor: None,
            endGamePaintable: None,
            endGameStatePaintable: None,
            nonBotPaintable: None,
            intermissionPaintable: None,
            startIntermissionPaintable: None,
            mainStateProcessor: None,
            processGameProcessor: None,
            highScoresFactoryInterface: None,
            startLevel: 0,
            mainMenuInputProcessor: None,
            popupMenuInputProcessor: None,
            menuInputProcessor: None,
            menuForm: None,
            formPaintable: None,
            openMenuPaintable: None,
            menuPaintable: None,
            currentTouchInputFactory: None,
            colorFillPaintable: None,
            baseGameStatistics: None,
            primaryPlayerQueue: None,
            secondaryPlayerQueue: None,
            BUILD_GAME: String::new(),
            gameTypeFactory: None,
            screenCapture: None,
            basicMotionGesturesHandler: None,
            gameKeyEventHandler: None,
            gameBehavior: None,
            menuBehavior: None,
            progressPaintable: None,
            fontHeightP: 0,
            gameCanvasStartListener: None,
            rawGameInputProcessor: None,
            rawInputProcessor: None,
            inputProcessor: None,
            YIELD_SLEEP: 0_i64,
        }
    }
}
impl std::ops::Deref for AllBinaryGameCanvas {
    type Target = RunnableCanvas;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryGameCanvas {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinaryGameCanvasDyn: crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn + crate::org::allbinary::game::displayable::canvas::PopupMenuInterface::PopupMenuInterface + crate::org::allbinary::game::IntermissionCompositeInterface::IntermissionCompositeInterface + crate::org::allbinary::game::IntermissionEnableListenerInterface::IntermissionEnableListenerInterface + crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface {
    fn as_AllBinaryGameCanvas(&self) -> &AllBinaryGameCanvas;
    fn as_AllBinaryGameCanvas_mut(&mut self) -> &mut AllBinaryGameCanvas;
    fn getInGameMenuBehavior(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BaseMenuBehavior::BaseMenuBehaviorDyn>>> { AllBinaryGameCanvas::getInGameMenuBehavior(self.as_AllBinaryGameCanvas_mut()) }
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { AllBinaryGameCanvas::onEvent(self.as_AllBinaryGameCanvas_mut(), eventObject) }
    fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) { AllBinaryGameCanvas::onDisplayChangeEvent(self.as_AllBinaryGameCanvas_mut(), displayChangeEvent) }
    fn updateMenuFromEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) { AllBinaryGameCanvas::updateMenuFromEvent(self.as_AllBinaryGameCanvas_mut(), displayChangeEvent) }
    fn initPopupMenu(&mut self) { AllBinaryGameCanvas::initPopupMenu(self.as_AllBinaryGameCanvas_mut()) }
    fn initMenu(&mut self) { AllBinaryGameCanvas::initMenu(self.as_AllBinaryGameCanvas_mut()) }
    fn initMenu2(&mut self) { AllBinaryGameCanvas::initMenu2(self.as_AllBinaryGameCanvas_mut()) }
    fn updateMenu(&mut self) { AllBinaryGameCanvas::updateMenu(self.as_AllBinaryGameCanvas_mut()) }
    fn updateMenu2(&mut self) { AllBinaryGameCanvas::updateMenu2(self.as_AllBinaryGameCanvas_mut()) }
    fn popupMenu2(&mut self) { AllBinaryGameCanvas::popupMenu2(self.as_AllBinaryGameCanvas_mut()) }
    fn closeMenu2(&mut self) { AllBinaryGameCanvas::closeMenu2(self.as_AllBinaryGameCanvas_mut()) }
    fn open(&mut self) { AllBinaryGameCanvas::open(self.as_AllBinaryGameCanvas_mut()) }
    fn close(&mut self) { AllBinaryGameCanvas::close(self.as_AllBinaryGameCanvas_mut()) }
    fn processorInit(&mut self) { AllBinaryGameCanvas::processorInit(self.as_AllBinaryGameCanvas_mut()) }
    fn setProcessGameProcessorInit(&mut self) { AllBinaryGameCanvas::setProcessGameProcessorInit(self.as_AllBinaryGameCanvas_mut()) }
    fn initSpecialPaint(&mut self) { AllBinaryGameCanvas::initSpecialPaint(self.as_AllBinaryGameCanvas_mut()) }
    fn init(&mut self, mut gameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>, mut buffered: bool) { AllBinaryGameCanvas::init(self.as_AllBinaryGameCanvas_mut(), gameLayerManager, buffered) }
    fn mediaInit(&mut self) { AllBinaryGameCanvas::mediaInit(self.as_AllBinaryGameCanvas_mut()) }
    fn initConfigurable(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { AllBinaryGameCanvas::initConfigurable(self.as_AllBinaryGameCanvas_mut(), abeClientInformation) }
    fn initAppOnReferenceFn(&self) -> fn(address: usize, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface>>>) -> () { |address, p1| crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas::initAppOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(address), p1) }
    fn initApp(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { AllBinaryGameCanvas::initApp(self.as_AllBinaryGameCanvas_mut(), abeClientInformation) }
    fn initTouch(&mut self) { AllBinaryGameCanvas::initTouch(self.as_AllBinaryGameCanvas_mut()) }
    fn updateCurrentTouchInputFactory(&mut self, mut nextTouchInput: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>>) { AllBinaryGameCanvas::updateCurrentTouchInputFactory(self.as_AllBinaryGameCanvas_mut(), nextTouchInput) }
    fn updateTouch(&mut self) { AllBinaryGameCanvas::updateTouch(self.as_AllBinaryGameCanvas_mut()) }
    fn updateTouch2(&mut self) { AllBinaryGameCanvas::updateTouch2(self.as_AllBinaryGameCanvas_mut()) }
    fn postInitTouch(&mut self) { AllBinaryGameCanvas::postInitTouch(self.as_AllBinaryGameCanvas_mut()) }
    fn addCommands(&mut self) { AllBinaryGameCanvas::addCommands(self.as_AllBinaryGameCanvas_mut()) }
    fn itemStateChanged(&mut self, mut item: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Item::ItemDyn>>>) { AllBinaryGameCanvas::itemStateChanged(self.as_AllBinaryGameCanvas_mut(), item) }
    fn updateScreenButtonPaintable(&mut self) { AllBinaryGameCanvas::updateScreenButtonPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn updateScreenButtonPaintable2(&mut self) { AllBinaryGameCanvas::updateScreenButtonPaintable2(self.as_AllBinaryGameCanvas_mut()) }
    fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>> { AllBinaryGameCanvas::getLayerManager(self.as_AllBinaryGameCanvas_mut()) }
    fn setLayerManager(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) { AllBinaryGameCanvas::setLayerManager(self.as_AllBinaryGameCanvas_mut(), layerManager) }
    fn isGameOver(&mut self) -> bool { AllBinaryGameCanvas::isGameOver(self.as_AllBinaryGameCanvas_mut()) }
    fn setGameOver(&mut self, mut gameOver: bool) { AllBinaryGameCanvas::setGameOver(self.as_AllBinaryGameCanvas_mut(), gameOver) }
    fn processGameOver(&mut self) { AllBinaryGameCanvas::processGameOver(self.as_AllBinaryGameCanvas_mut()) }
    fn isHighScoreSubmitted(&mut self) -> bool { AllBinaryGameCanvas::isHighScoreSubmitted(self.as_AllBinaryGameCanvas_mut()) }
    fn setHighScoreSubmitted(&mut self, mut highScoreSubmitted: bool) { AllBinaryGameCanvas::setHighScoreSubmitted(self.as_AllBinaryGameCanvas_mut(), highScoreSubmitted) }
    fn getGameState(&mut self) -> Option<Rc<RefCell<GameState>>> { AllBinaryGameCanvas::getGameState(self.as_AllBinaryGameCanvas_mut()) }
    fn setGameState(&mut self, mut gameState: Option<Rc<RefCell<GameState>>>) { AllBinaryGameCanvas::setGameState(self.as_AllBinaryGameCanvas_mut(), gameState) }
    fn updateGameState(&mut self) { AllBinaryGameCanvas::updateGameState(self.as_AllBinaryGameCanvas_mut()) }
    fn updateGameKeyEventProcessor(&mut self) { AllBinaryGameCanvas::updateGameKeyEventProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn removeAllGameKeyInputListenersOnBuild(&mut self) { AllBinaryGameCanvas::removeAllGameKeyInputListenersOnBuild(self.as_AllBinaryGameCanvas_mut()) }
    fn removeAllGameKeyInputListeners(&mut self) { AllBinaryGameCanvas::removeAllGameKeyInputListeners(self.as_AllBinaryGameCanvas_mut()) }
    fn removeAllGameKeyInputListeners2(&mut self) { AllBinaryGameCanvas::removeAllGameKeyInputListeners2(self.as_AllBinaryGameCanvas_mut()) }
    fn removeKeyInputListener(&mut self, mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>) { AllBinaryGameCanvas::removeKeyInputListener(self.as_AllBinaryGameCanvas_mut(), playerGameInput) }
    fn updateEndGameProcessor(&mut self) { AllBinaryGameCanvas::updateEndGameProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn updateEndGameProcessor2(&mut self) { AllBinaryGameCanvas::updateEndGameProcessor2(self.as_AllBinaryGameCanvas_mut()) }
    fn buildGameInitOnReferenceFn(&self) -> fn(address: usize, p1: bool) -> () { |address, p1| crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas::buildGameInitOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(address), p1) }
    fn buildGameInit(&mut self, mut isPortion: bool) { AllBinaryGameCanvas::buildGameInit(self.as_AllBinaryGameCanvas_mut(), isPortion) }
    fn cleanupGame(&mut self) { AllBinaryGameCanvas::cleanupGame(self.as_AllBinaryGameCanvas_mut()) }
    fn loadResourceLoadingLevel(&mut self, mut resourceLoadingLevel: Option<Rc<RefCell<ResourceLoadingLevel>>>) { AllBinaryGameCanvas::loadResourceLoadingLevel(self.as_AllBinaryGameCanvas_mut(), resourceLoadingLevel) }
    fn loadResources(&mut self, mut level: i32) { AllBinaryGameCanvas::loadResources(self.as_AllBinaryGameCanvas_mut(), level) }
    fn updateColor(&mut self) { AllBinaryGameCanvas::updateColor(self.as_AllBinaryGameCanvas_mut()) }
    fn buildGame(&mut self, mut portion: i32) { AllBinaryGameCanvas::buildGame(self.as_AllBinaryGameCanvas_mut(), portion) }
    fn buildGame2(&mut self) { AllBinaryGameCanvas::buildGame2(self.as_AllBinaryGameCanvas_mut()) }
    fn addKeyInputListener(&mut self, mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>) { AllBinaryGameCanvas::addKeyInputListener(self.as_AllBinaryGameCanvas_mut(), playerGameInput) }
    fn setGameCanvasStartListener(&mut self, mut gameCanvasStartListener: Option<Rc<RefCell<dyn DemoPaintableInterface>>>) { AllBinaryGameCanvas::setGameCanvasStartListener(self.as_AllBinaryGameCanvas_mut(), gameCanvasStartListener) }
    fn loadState(&mut self) { AllBinaryGameCanvas::loadState(self.as_AllBinaryGameCanvas_mut()) }
    fn getLoadStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { AllBinaryGameCanvas::getLoadStateHashtable(self.as_AllBinaryGameCanvas_mut()) }
    fn setLoadStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) { AllBinaryGameCanvas::setLoadStateHashtable(self.as_AllBinaryGameCanvas_mut(), hashtable) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { AllBinaryGameCanvas::getCurrentStateHashtable(self.as_AllBinaryGameCanvas_mut()) }
    fn paintGameOver(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { AllBinaryGameCanvas::paintGameOver(self.as_AllBinaryGameCanvas_mut(), graphics) }
    fn clear(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { AllBinaryGameCanvas::clear(self.as_AllBinaryGameCanvas_mut(), graphics) }
    fn processEndLevelIntermissionGameState(&mut self) { AllBinaryGameCanvas::processEndLevelIntermissionGameState(self.as_AllBinaryGameCanvas_mut()) }
    fn nonBotPaint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { AllBinaryGameCanvas::nonBotPaint(self.as_AllBinaryGameCanvas_mut(), graphics) }
    fn paintIntermission(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { AllBinaryGameCanvas::paintIntermission(self.as_AllBinaryGameCanvas_mut(), graphics) }
    fn handleRawKey(&mut self, mut keyCode: i32, mut deviceId: i32, mut repeated: bool) { AllBinaryGameCanvas::handleRawKey(self.as_AllBinaryGameCanvas_mut(), keyCode, deviceId, repeated) }
    fn endProgress(&mut self, mut isProgress: bool) -> i32 { AllBinaryGameCanvas::endProgress(self.as_AllBinaryGameCanvas_mut(), isProgress) }
    fn processPlayingGameOnReferenceFn(&self) -> fn(address: usize) -> () { |address| crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas::processPlayingGameOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(address)) }
    fn processPlayingGame(&mut self) { AllBinaryGameCanvas::processPlayingGame(self.as_AllBinaryGameCanvas_mut()) }
    fn threadInitOnReferenceFn(&self) -> fn(address: usize) -> () { |address| crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas::threadInitOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>(address)) }
    fn threadInit(&mut self) { AllBinaryGameCanvas::threadInit(self.as_AllBinaryGameCanvas_mut()) }
    fn processGame(&mut self) { AllBinaryGameCanvas::processGame(self.as_AllBinaryGameCanvas_mut()) }
    fn notifyDonePainting(&mut self) { AllBinaryGameCanvas::notifyDonePainting(self.as_AllBinaryGameCanvas_mut()) }
    fn shouldWait(&mut self) { AllBinaryGameCanvas::shouldWait(self.as_AllBinaryGameCanvas_mut()) }
    fn run2(&mut self) { AllBinaryGameCanvas::run2(self.as_AllBinaryGameCanvas_mut()) }
    fn run3(&mut self) { AllBinaryGameCanvas::run3(self.as_AllBinaryGameCanvas_mut()) }
    fn end(&mut self) { AllBinaryGameCanvas::end(self.as_AllBinaryGameCanvas_mut()) }
    fn endGameThread(&mut self) { AllBinaryGameCanvas::endGameThread(self.as_AllBinaryGameCanvas_mut()) }
    fn createHighScore(&mut self, mut score: i64) -> Option<Rc<RefCell<HighScore>>> { AllBinaryGameCanvas::createHighScore(self.as_AllBinaryGameCanvas_mut(), score) }
    fn setHighScore(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut name: String, mut score: i64, mut autoSubmit: bool, mut isLast: bool) { AllBinaryGameCanvas::setHighScore(self.as_AllBinaryGameCanvas_mut(), abeClientInformation, name, score, autoSubmit, isLast) }
    fn setHighScore2(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut name: String, mut score: i64, mut autoSubmit: bool, mut isLast: bool) { AllBinaryGameCanvas::setHighScore2(self.as_AllBinaryGameCanvas_mut(), abeClientInformation, name, score, autoSubmit, isLast) }
    fn getGameStateTimeHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>> { AllBinaryGameCanvas::getGameStateTimeHelper(self.as_AllBinaryGameCanvas_mut()) }
    fn setInitialized(&mut self, mut initialized: bool) { AllBinaryGameCanvas::setInitialized(self.as_AllBinaryGameCanvas_mut(), initialized) }
    fn isInitialized(&mut self) -> bool { AllBinaryGameCanvas::isInitialized(self.as_AllBinaryGameCanvas_mut()) }
    fn getSourceId(&mut self) -> i32 { AllBinaryGameCanvas::getSourceId(self.as_AllBinaryGameCanvas_mut()) }
    fn setProgressPaintable(&mut self, mut paintable: Option<Rc<RefCell<dyn PaintableInterface>>>) { AllBinaryGameCanvas::setProgressPaintable(self.as_AllBinaryGameCanvas_mut(), paintable) }
    fn setTouchPaintableP(&mut self, mut paintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setTouchPaintableP(self.as_AllBinaryGameCanvas_mut(), paintable) }
    fn getTouchPaintableP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getTouchPaintableP(self.as_AllBinaryGameCanvas_mut()) }
    fn setEndGamePaintable(&mut self, mut endGamePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setEndGamePaintable(self.as_AllBinaryGameCanvas_mut(), endGamePaintable) }
    fn getEndGamePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getEndGamePaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn setIntermissionPaintable(&mut self, mut intermissionPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setIntermissionPaintable(self.as_AllBinaryGameCanvas_mut(), intermissionPaintable) }
    fn getIntermissionPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getIntermissionPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn getEndGameInfoP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::EndGameInfo::EndGameInfoDyn>>> { AllBinaryGameCanvas::getEndGameInfoP(self.as_AllBinaryGameCanvas_mut()) }
    fn setHighScoresPaintable(&mut self, mut highScoresPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setHighScoresPaintable(self.as_AllBinaryGameCanvas_mut(), highScoresPaintable) }
    fn getHighScoresPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getHighScoresPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn getRealHighScoresPaintable(&mut self) -> Option<Rc<RefCell<HighScoresPaintable>>> { AllBinaryGameCanvas::getRealHighScoresPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn clearPlayerGameInputList(&mut self) { AllBinaryGameCanvas::clearPlayerGameInputList(self.as_AllBinaryGameCanvas_mut()) }
    fn addPlayerGameInput(&mut self, mut playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>) { AllBinaryGameCanvas::addPlayerGameInput(self.as_AllBinaryGameCanvas_mut(), playerGameInput) }
    fn setMenuInputProcessor(&mut self, mut menuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>) { AllBinaryGameCanvas::setMenuInputProcessor(self.as_AllBinaryGameCanvas_mut(), menuInputProcessor) }
    fn getMenuInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>> { AllBinaryGameCanvas::getMenuInputProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn getMenuForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> { AllBinaryGameCanvas::getMenuForm(self.as_AllBinaryGameCanvas_mut()) }
    fn setMenuForm(&mut self, mut menuForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>) { AllBinaryGameCanvas::setMenuForm(self.as_AllBinaryGameCanvas_mut(), menuForm) }
    fn getStartLevel(&mut self) -> i32 { AllBinaryGameCanvas::getStartLevel(self.as_AllBinaryGameCanvas_mut()) }
    fn setStartLevel(&mut self, mut startLevel: i32) { AllBinaryGameCanvas::setStartLevel(self.as_AllBinaryGameCanvas_mut(), startLevel) }
    fn setTouchButtonsPaintable(&mut self, mut touchButtonsPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setTouchButtonsPaintable(self.as_AllBinaryGameCanvas_mut(), touchButtonsPaintable) }
    fn getTouchButtonsPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getTouchButtonsPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn setGameInputProcessor(&mut self, mut gameInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) { AllBinaryGameCanvas::setGameInputProcessor(self.as_AllBinaryGameCanvas_mut(), gameInputProcessor) }
    fn getGameInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> { AllBinaryGameCanvas::getGameInputProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn setEndGameProcessor(&mut self, mut endGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) { AllBinaryGameCanvas::setEndGameProcessor(self.as_AllBinaryGameCanvas_mut(), endGameProcessor) }
    fn getEndGameProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> { AllBinaryGameCanvas::getEndGameProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn setEndGameStatePaintable(&mut self, mut endGameStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setEndGameStatePaintable(self.as_AllBinaryGameCanvas_mut(), endGameStatePaintable) }
    fn getEndGameStatePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getEndGameStatePaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn setNonBotPaintableP(&mut self, mut nonBotPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setNonBotPaintableP(self.as_AllBinaryGameCanvas_mut(), nonBotPaintable) }
    fn getNonBotPaintableP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getNonBotPaintableP(self.as_AllBinaryGameCanvas_mut()) }
    fn setStartIntermissionPaintable(&mut self, mut startIntermissionPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>>) { AllBinaryGameCanvas::setStartIntermissionPaintable(self.as_AllBinaryGameCanvas_mut(), startIntermissionPaintable) }
    fn getStartIntermissionPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>> { AllBinaryGameCanvas::getStartIntermissionPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn setMainStateProcessor(&mut self, mut mainStateProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) { AllBinaryGameCanvas::setMainStateProcessor(self.as_AllBinaryGameCanvas_mut(), mainStateProcessor) }
    fn getMainStateProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> { AllBinaryGameCanvas::getMainStateProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn setProcessGameProcessor(&mut self, mut processGameProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>>) { AllBinaryGameCanvas::setProcessGameProcessor(self.as_AllBinaryGameCanvas_mut(), processGameProcessor) }
    fn getProcessGameProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>> { AllBinaryGameCanvas::getProcessGameProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn setOpenMenuPaintable(&mut self, mut openMenuPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setOpenMenuPaintable(self.as_AllBinaryGameCanvas_mut(), openMenuPaintable) }
    fn getOpenMenuPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getOpenMenuPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn setPopupMenuInputProcessor(&mut self, mut popupMenuInputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>>) { AllBinaryGameCanvas::setPopupMenuInputProcessor(self.as_AllBinaryGameCanvas_mut(), popupMenuInputProcessor) }
    fn getPopupMenuInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::BasicMenuInputProcessor::BasicMenuInputProcessorDyn>>> { AllBinaryGameCanvas::getPopupMenuInputProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn getSensorGameUpdateProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::input::gyro::SensorGameUpdateProcessor::SensorGameUpdateProcessorDyn>>> { AllBinaryGameCanvas::getSensorGameUpdateProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn getRawGameInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>> { AllBinaryGameCanvas::getRawGameInputProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn getRawInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>> { AllBinaryGameCanvas::getRawInputProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn setInputProcessor(&mut self, mut inputProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>>) { AllBinaryGameCanvas::setInputProcessor(self.as_AllBinaryGameCanvas_mut(), inputProcessor) }
    fn getInputProcessor(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::InputProcessor::InputProcessorDyn>>> { AllBinaryGameCanvas::getInputProcessor(self.as_AllBinaryGameCanvas_mut()) }
    fn setMenuPaintable(&mut self, mut menuPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setMenuPaintable(self.as_AllBinaryGameCanvas_mut(), menuPaintable) }
    fn getMenuPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getMenuPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn setFormPaintable(&mut self, mut formPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setFormPaintable(self.as_AllBinaryGameCanvas_mut(), formPaintable) }
    fn getFormPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getFormPaintable(self.as_AllBinaryGameCanvas_mut()) }
    fn setGameSpecificPaintableP(&mut self, mut gameSpecificPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { AllBinaryGameCanvas::setGameSpecificPaintableP(self.as_AllBinaryGameCanvas_mut(), gameSpecificPaintable) }
    fn getGameSpecificPaintableP(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { AllBinaryGameCanvas::getGameSpecificPaintableP(self.as_AllBinaryGameCanvas_mut()) }
    fn isRunningInAnotherThread(&mut self) -> bool { AllBinaryGameCanvas::isRunningInAnotherThread(self.as_AllBinaryGameCanvas_mut()) }
}
impl AllBinaryGameCanvasDyn for AllBinaryGameCanvas {
    fn as_AllBinaryGameCanvas(&self) -> &AllBinaryGameCanvas { self }
    fn as_AllBinaryGameCanvas_mut(&mut self) -> &mut AllBinaryGameCanvas { self }
}

impl crate::javax::microedition::lcdui::Canvas::CanvasDyn for AllBinaryGameCanvas {
    fn as_Canvas(&self) -> &crate::javax::microedition::lcdui::Canvas::Canvas { &self.base.base.base }
    fn as_Canvas_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Canvas::Canvas { &mut self.base.base.base }
}
impl crate::javax::microedition::lcdui::Displayable::DisplayableDyn for AllBinaryGameCanvas {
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
impl crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvasDyn for AllBinaryGameCanvas {
    fn as_RunnableCanvas(&self) -> &crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas { &self.base }
    fn as_RunnableCanvas_mut(&mut self) -> &mut crate::org::allbinary::canvas::RunnableCanvas::RunnableCanvas { &mut self.base }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
    fn setRunning(&mut self, mut running: bool) { Self::setRunning(self, running) }
    fn setCurrentThread(&mut self) { Self::setCurrentThread(self) }
    fn processSleep(&mut self) { Self::processSleep(self) }
    fn isPausable(&mut self) -> bool { Self::isPausable(self) }
    fn isSingleThread(&mut self) -> bool { Self::isSingleThread(self) }
    fn run(&mut self) { Self::run(self) }
    fn getType(&mut self) -> i32 { Self::getType(self) }
}
impl crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn for AllBinaryGameCanvas {
    fn as_MyCanvas(&self) -> &crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &self.base.base }
    fn as_MyCanvas_mut(&mut self) -> &mut crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &mut self.base.base }
    fn isPaused(&mut self) -> bool { Self::isPaused(self) }
    fn pause(&mut self) { Self::pause(self) }
    fn unPause(&mut self) { Self::unPause(self) }
    fn draw(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::draw(self, graphics) }
    fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { Self::keyPressedByDevice(self, keyCode, deviceId) }
    fn keyRepeatedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { Self::keyRepeatedByDevice(self, keyCode, deviceId) }
    fn keyReleasedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { Self::keyReleasedByDevice(self, keyCode, deviceId) }
}
impl crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface for AllBinaryGameCanvas {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeAllCommands(&mut self) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeAllCommands(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
}


