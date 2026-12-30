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
// package org.allbinary.game.score.displayable
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::TextField::TextField;
use crate::org::allbinary::PostGameCommandFactory::PostGameCommandFactory;
use crate::org::allbinary::game::GameInfo::GameInfo;
use crate::org::allbinary::game::score::HighScore::HighScore;
use crate::org::allbinary::game::score::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;
use crate::org::allbinary::game::score::HighScoresFactoryInterface::HighScoresFactoryInterface;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox;
use crate::org::allbinary::graphics::paint::NullPaintable::NullPaintable;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::graphics::paint::SimpleTextPaintable::SimpleTextPaintable;
use crate::org::allbinary::input::event::VirtualKeyboardEventHandler::VirtualKeyboardEventHandler;
use crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem;
use crate::org::allbinary::logic::system::os::OperatingSystemFactory::OperatingSystemFactory;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::org::allbinary::logic::system::security::licensing::InApplicationPurchaseFactory::InApplicationPurchaseFactory;
use crate::java::lang::Exception::*;
use super::HighScoreUtil::HighScoreUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HighScoreTextBox {
    pub base: CustomTextBox,
    pub virtualKeyboardEventHandler: Option<Rc<RefCell<VirtualKeyboardEventHandler>>>,
    pub highScoreUtil: Option<Rc<RefCell<HighScoreUtil>>>,
    pub pleaseWait: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub paintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub submitted: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HighScoreTextBox
impl crate::java::lang::JavaCycles::JavaTrace for HighScoreTextBox {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.virtualKeyboardEventHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.highScoreUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.pleaseWait, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.paintable, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.virtualKeyboardEventHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.highScoreUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.pleaseWait);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.paintable);
    }
}

impl crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener for HighScoreTextBox {
    fn open(&mut self) { Self::open(self) }
    fn close(&mut self) { Self::close(self) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for HighScoreTextBox {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvas::onEvent(crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn::as_GameCommandCanvas_mut(self), p1) }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for HighScoreTextBox {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvas::getSourceId(crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn::as_GameCommandCanvas_mut(self)) }
}
impl crate::org::allbinary::graphics::displayable::event::DisplayChangeEventListener::DisplayChangeEventListener for HighScoreTextBox {
    fn onDisplayChangeEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::displayable::event::DisplayChangeEvent::DisplayChangeEvent>>>) { crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvas::onDisplayChangeEvent(crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn::as_GameCommandCanvas_mut(self), p1) }
}

impl HighScoreTextBox {
    

    pub fn new_struct(mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut highScoresHelper: Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>, mut name: String, mut highScore: Option<Rc<RefCell<HighScore>>>, mut backgrounBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(highScoresFactoryInterface, highScoresHelper, abeClientInformation, gameInfo, cmdListener, name, highScore, backgrounBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut highScoresHelper: Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>, mut name: String, mut highScore: Option<Rc<RefCell<HighScore>>>, mut backgrounBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(cmdListener.clone(), String::from("New High Score Enter Name:"), name.clone(), 12, crate::javax::microedition::lcdui::TextField::TextField_ANY.with(Clone::clone).clone(), { let java_argument = Font::getDefaultFont(); java_argument }, backgrounBasicColor.clone(), foregroundBasicColor.clone());
        this.virtualKeyboardEventHandler = VirtualKeyboardEventHandler::getInstance();
        this.pleaseWait = SimpleTextPaintable::new(({ let java_field = jcall!(this.commonStrings).PLEASE_WAIT.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>);
        this.paintable = NullPaintable::getInstance();
        this.submitted = false;
        // super(...) is in the struct literal above
        this.highScoreUtil = HighScoreUtil::new(highScoresFactoryInterface.clone(), highScoresHelper.clone(), abeClientInformation.clone(), gameInfo.clone(), cmdListener.clone(), name.clone(), highScore.clone());
        let mut operatingSystemInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>> = jcall!(OperatingSystemFactory::getInstance()).getOperatingSystemInstance();
        if jcall!(operatingSystemInterface).as_GenericOperatingSystem_mut().isOverScan() {
            let mut username: String = jcall!(InApplicationPurchaseFactory::getInstance()).getUserName();
            jcall!(this.getTextFieldItem()).setString(username.clone());
        }
    }

    pub fn new(mut highScoresFactoryInterface: Option<Rc<RefCell<dyn HighScoresFactoryInterface>>>, mut highScoresHelper: Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>, mut gameInfo: Option<Rc<RefCell<GameInfo>>>, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>, mut name: String, mut highScore: Option<Rc<RefCell<HighScore>>>, mut backgrounBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(highScoresFactoryInterface, highScoresHelper, abeClientInformation, gameInfo, cmdListener, name, highScore, backgrounBasicColor, foregroundBasicColor);
        this
    }
    

    pub fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) {
        self.removeAllCommands();
        jcall!(PostGameCommandFactory::getInstance()).addCommands(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
        { let java_arguments = (crate::org::allbinary::game::score::displayable::HighScoreUtil::HighScoreUtil_SUBMIT_TEXTBOX_COMMAND.with(Clone::clone).clone(),); self.addCommand(java_arguments.0) };
        self.setCommandListener(cmdListener.clone());
    }
    

    pub fn open(&mut self) {
        jcall!(self.virtualKeyboardEventHandler).open();
        self.paintable = { let java_value = (NullPaintable::getInstance()).clone(); java_value };
        self.base.open();
    }
    

    // throws Exception
    pub fn close(&mut self) {
        jcall!(self.virtualKeyboardEventHandler).close();
        self.paintable = self.pleaseWait.clone();
        jcall!(self.repaintBehavior).onChangeRepaint(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
        self.base.close();
        { let java_arguments = (crate::org::allbinary::game::score::displayable::HighScoreUtil::HighScoreUtil_SUBMIT_TEXTBOX_COMMAND.with(Clone::clone).clone(),); self.removeCommand(java_arguments.0) };
        self.update();
        if self.submitted {
            jcall!(self.highScoreUtil).saveHighScore();
        } else {
        }
        self.paintable = { let java_value = (NullPaintable::getInstance()).clone(); java_value };
        jcall!(self.repaintBehavior).onChangeRepaint(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
    }
    

    // throws Exception
    pub fn update(&mut self) {
        let mut name: String = jcall!(self.getTextFieldItem()).getString();
        jcall!(self.highScoreUtil).update(name.clone());
        self.base.update();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(),); self.base.paint(java_arguments.0) };
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!(self.paintable), graphics.clone());
    }
    

    pub fn saveHighScore(&mut self) {
        jcall!(self.highScoreUtil).saveHighScore();
    }
    

    pub fn submit(&mut self) {
        jcall!(self.highScoreUtil).submit(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::event::DisplayChangeEventListener::DisplayChangeEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::event::DisplayChangeEventListener::DisplayChangeEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::RawKeyEventListener::RawKeyEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::RawKeyEventListener::RawKeyEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HighScoreTextBox CustomTextBox GameCommandCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HighScoreTextBox CustomTextBox GameCommandCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " HighScoreTextBox CustomTextBox GameCommandCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " HighScoreTextBox CustomTextBox GameCommandCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " HighScoreTextBox CustomTextBox GameCommandCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " HighScoreTextBox CustomTextBox GameCommandCanvas MyCanvas Canvas Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CustomTextBox::default_struct(),
            virtualKeyboardEventHandler: None,
            highScoreUtil: None,
            pleaseWait: None,
            paintable: None,
            submitted: false,
        }
    }
}
impl std::ops::Deref for HighScoreTextBox {
    type Target = CustomTextBox;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HighScoreTextBox {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::javax::microedition::lcdui::Canvas::CanvasDyn for HighScoreTextBox {
    fn as_Canvas(&self) -> &crate::javax::microedition::lcdui::Canvas::Canvas { &self.base.base.base.base }
    fn as_Canvas_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Canvas::Canvas { &mut self.base.base.base.base }
}
impl crate::javax::microedition::lcdui::Displayable::DisplayableDyn for HighScoreTextBox {
    fn as_Displayable(&self) -> &crate::javax::microedition::lcdui::Displayable::Displayable { &self.base.base.base.base.base }
    fn as_Displayable_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Displayable::Displayable { &mut self.base.base.base.base.base }
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn hideNotify(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::hideNotify(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn keyPressed(&mut self, p1: i32) { crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox::keyPressed(crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn::as_CustomTextBox_mut(self), p1) }
    fn keyRepeated(&mut self, p1: i32) { crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox::keyRepeated(crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn::as_CustomTextBox_mut(self), p1) }
    fn keyReleased(&mut self, p1: i32) { crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox::keyReleased(crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn::as_CustomTextBox_mut(self), p1) }
    fn pointerPressed(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerPressed(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn pointerReleased(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerReleased(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn pointerDragged(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::pointerDragged(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn repaint(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn repaint4(&mut self, p1: i32, p2: i32, p3: i32, p4: i32) { crate::javax::microedition::lcdui::Canvas::Canvas::repaint4(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self), p1, p2, p3, p4) }
    fn sizeChanged2(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::sizeChanged2(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1, p2) }
    fn showNotify(&mut self) { crate::javax::microedition::lcdui::Canvas::Canvas::showNotify(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
    fn setFullScreenMode(&mut self, p1: bool) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setFullScreenMode(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getTypeAsInt(&mut self) -> i32 { crate::javax::microedition::lcdui::Canvas::Canvas::getTypeAsInt(crate::javax::microedition::lcdui::Canvas::CanvasDyn::as_Canvas_mut(self)) }
}
impl crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn for HighScoreTextBox {
    fn as_GameCommandCanvas(&self) -> &crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvas { &self.base.base }
    fn as_GameCommandCanvas_mut(&mut self) -> &mut crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvas { &mut self.base.base }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
    fn open(&mut self) { Self::open(self) }
    fn close(&mut self) { Self::close(self) }
    fn update(&mut self) { Self::update(self) }
}
impl crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn for HighScoreTextBox {
    fn as_CustomTextBox(&self) -> &crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox { &self.base }
    fn as_CustomTextBox_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox { &mut self.base }
    fn submit(&mut self) { Self::submit(self) }
}
impl crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn for HighScoreTextBox {
    fn as_MyCanvas(&self) -> &crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &self.base.base.base }
    fn as_MyCanvas_mut(&mut self) -> &mut crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas { &mut self.base.base.base }
    fn keyPressedByDevice(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox::keyPressedByDevice(crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn::as_CustomTextBox_mut(self), p1, p2) }
    fn keyRepeatedByDevice(&mut self, p1: i32, p2: i32) { crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvas::keyRepeatedByDevice(crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn::as_GameCommandCanvas_mut(self), p1, p2) }
    fn keyReleasedByDevice(&mut self, p1: i32, p2: i32) { crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox::keyReleasedByDevice(crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn::as_CustomTextBox_mut(self), p1, p2) }
}
impl crate::org::allbinary::graphics::displayable::DisplayableInterface::DisplayableInterface for HighScoreTextBox {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getHeight(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::getWidth(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
    fn removeCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn setCommandListener(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::CommandListener::CommandListener>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::setCommandListener(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::RawKeyEventListener::RawKeyEventListener for HighScoreTextBox {
    fn onEventRaw(&mut self, p1: i32, p2: i32, p3: bool) { crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBox::onEventRaw(crate::org::allbinary::graphics::form::item::CustomTextBox::CustomTextBoxDyn::as_CustomTextBox_mut(self), p1, p2, p3) }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for HighScoreTextBox {
    fn updateMeasurement(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvas::updateMeasurement(crate::org::allbinary::game::displayable::canvas::GameCommandCanvas::GameCommandCanvasDyn::as_GameCommandCanvas_mut(self), p1) }
}
impl crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface for HighScoreTextBox {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::addCommand(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self), p1) }
    fn removeAllCommands(&mut self) { crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas::removeAllCommands(crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn::as_MyCanvas_mut(self)) }
}


