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
// package org.allbinary.game.configuration
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Choice::Choice;
use crate::javax::microedition::lcdui::Command::Command;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::org::allbinary::game::commands::GameCommandsFactory::GameCommandsFactory;
use crate::org::allbinary::game::configuration::feature::GameFeatureFormUtil::GameFeatureFormUtil;
use crate::org::allbinary::game::configuration::feature::InGameFeatureChoiceGroups::InGameFeatureChoiceGroups;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InGameOptionsForm {
    pub base: CommandForm,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InGameOptionsForm
impl crate::java::lang::JavaCycles::JavaTrace for InGameOptionsForm {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static InGameOptionsForm_DISPLAY: crate::JavaStatic<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>> = crate::JavaStatic::new(|| Command::new4(String::from("Options In Game"), { let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, crate::javax::microedition::lcdui::Command::Command_SCREEN.with(Clone::clone).clone(), 1).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>));
pub static InGameOptionsForm_SAVE: crate::JavaStatic<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>> = crate::JavaStatic::new(|| Command::new4(String::from("Save"), { let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, crate::javax::microedition::lcdui::Command::Command_SCREEN.with(Clone::clone).clone(), 1).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>));
pub static InGameOptionsForm_DEFAULT: crate::JavaStatic<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>> = crate::JavaStatic::new(|| Command::new4(String::from("Default"), { let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, crate::javax::microedition::lcdui::Command::Command_SCREEN.with(Clone::clone).clone(), 1).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>));
impl crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface for InGameOptionsForm {
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm::addCommand(crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn::as_CommandForm_mut(self), p1) }
    fn removeAllCommands(&mut self) { crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm::removeAllCommands(crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn::as_CommandForm_mut(self)) }
}
impl crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener for InGameOptionsForm {
    fn open(&mut self) { crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm::open(crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn::as_CommandForm_mut(self)) }
    fn close(&mut self) { crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm::close(crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn::as_CommandForm_mut(self)) }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for InGameOptionsForm {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm::getSourceId(crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn::as_CommandForm_mut(self)) }
}

impl InGameOptionsForm {
    

    pub fn new_struct(mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut title: String, mut backgrounBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(commandListener, title, backgrounBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut title: String, mut backgrounBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(commandListener.clone(), title.clone(), backgrounBasicColor.clone(), foregroundBasicColor.clone());
        // super(...) is in the struct literal above
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        let mut gameFeatureFormUtil: Option<Rc<RefCell<GameFeatureFormUtil>>> = GameFeatureFormUtil::getInstance();
        { let java_receiver = gameFeatureFormUtil.clone(); let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)), { let java_argument = jcall!(InGameFeatureChoiceGroups::getExclusiveInstance()).get(); java_argument }, crate::javax::microedition::lcdui::Choice::Choice_EXCLUSIVE.with(Clone::clone).clone(),); jcall!(java_receiver).addChoiceGroup(java_arguments.0, java_arguments.1, java_arguments.2); };
        { let java_receiver = gameFeatureFormUtil.clone(); let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)), { let java_argument = jcall!(InGameFeatureChoiceGroups::getMultipleInstance()).get(); java_argument }, crate::javax::microedition::lcdui::Choice::Choice_MULTIPLE.with(Clone::clone).clone(),); jcall!(java_receiver).addChoiceGroup(java_arguments.0, java_arguments.1, java_arguments.2); };
        { let java_arguments = (commandListener.clone(),); this.initCommands(java_arguments.0) };
    }

    pub fn new(mut commandListener: Option<Rc<RefCell<dyn CommandListener>>>, mut title: String, mut backgrounBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(commandListener, title, backgrounBasicColor, foregroundBasicColor);
        this
    }
    

    pub fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) {
        self.removeAllCommands();
        { let java_arguments = (({ let java_field = jcall!(GameCommandsFactory::getInstance()).CLOSE_AND_SHOW_GAME_CANVAS.clone(); java_field }).clone(),); self.addCommand(java_arguments.0) };
        { let java_arguments = (InGameOptionsForm_DEFAULT.with(Clone::clone).clone(),); self.addCommand(java_arguments.0) };
        self.setCommandListener(cmdListener.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::command::MyCommandInterface::MyCommandInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::MenuListener::MenuListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " InGameOptionsForm CommandForm Form Screen Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Form::FormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Form::FormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " InGameOptionsForm CommandForm Form Screen Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Form::FormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Form::FormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " InGameOptionsForm CommandForm Form Screen Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Form::FormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Form::FormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " InGameOptionsForm CommandForm Form Screen Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " InGameOptionsForm CommandForm Form Screen Displayable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CommandForm::default_struct(),
        }
    }
}
impl std::ops::Deref for InGameOptionsForm {
    type Target = CommandForm;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for InGameOptionsForm {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::javax::microedition::lcdui::Displayable::DisplayableDyn for InGameOptionsForm {
    fn as_Displayable(&self) -> &crate::javax::microedition::lcdui::Displayable::Displayable { &self.base.base.base.base }
    fn as_Displayable_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Displayable::Displayable { &mut self.base.base.base.base }
    fn addCommand(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>) { crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm::addCommand(crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn::as_CommandForm_mut(self), p1) }
    fn getWidth(&mut self) -> i32 { crate::javax::microedition::lcdui::Form::Form::getWidth(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self)) }
    fn getHeight(&mut self) -> i32 { crate::javax::microedition::lcdui::Form::Form::getHeight(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self)) }
    fn getCommands(&mut self) -> Option<Rc<RefCell<crate::Vector<crate::JavaObject>>>> { crate::javax::microedition::lcdui::Form::Form::getCommands(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self)) }
    fn hideNotify(&mut self) { crate::javax::microedition::lcdui::Form::Form::hideNotify(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self)) }
    fn keyPressed(&mut self, p1: i32) { crate::javax::microedition::lcdui::Form::Form::keyPressed(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self), p1) }
    fn keyRepeated(&mut self, p1: i32) { crate::javax::microedition::lcdui::Screen::Screen::keyRepeated(crate::javax::microedition::lcdui::Screen::ScreenDyn::as_Screen_mut(self), p1) }
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::javax::microedition::lcdui::Screen::Screen::paint(crate::javax::microedition::lcdui::Screen::ScreenDyn::as_Screen_mut(self), p1) }
    fn repaint(&mut self) { crate::javax::microedition::lcdui::Screen::Screen::repaint(crate::javax::microedition::lcdui::Screen::ScreenDyn::as_Screen_mut(self)) }
    fn showNotify(&mut self) { crate::javax::microedition::lcdui::Form::Form::showNotify(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self)) }
}
impl crate::javax::microedition::lcdui::Form::FormDyn for InGameOptionsForm {
    fn as_Form(&self) -> &crate::javax::microedition::lcdui::Form::Form { &self.base.base }
    fn as_Form_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Form::Form { &mut self.base.base }
}
impl crate::javax::microedition::lcdui::Screen::ScreenDyn for InGameOptionsForm {
    fn as_Screen(&self) -> &crate::javax::microedition::lcdui::Screen::Screen { &self.base.base.base }
    fn as_Screen_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Screen::Screen { &mut self.base.base.base }
    fn traverse(&mut self, p1: i32, p2: i32, p3: i32) -> i32 { crate::javax::microedition::lcdui::Form::Form::traverse(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self), p1, p2, p3) }
    fn paintContent(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) -> i32 { crate::javax::microedition::lcdui::Form::Form::paintContent(crate::javax::microedition::lcdui::Form::FormDyn::as_Form_mut(self), p1) }
}
impl crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandFormDyn for InGameOptionsForm {
    fn as_CommandForm(&self) -> &crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm { &self.base }
    fn as_CommandForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::displayable::screen::CommandForm::CommandForm { &mut self.base }
    fn initCommands(&mut self, mut cmdListener: Option<Rc<RefCell<dyn CommandListener>>>) { Self::initCommands(self, cmdListener) }
}


