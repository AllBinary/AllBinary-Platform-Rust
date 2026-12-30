// Generated Code Do Not Modify
// package org.allbinary.graphics.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::RectangleFactory::RectangleFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::java::lang::Exception::*;
use super::ABCustomForm::ABCustomForm;
use super::FormType::FormType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PaintableForm {
    pub base: ABCustomForm,
    pub canvasStrings: Option<Rc<RefCell<CanvasStrings>>>,
    pub rectangle: Option<Rc<RefCell<Rectangle>>>,
    pub x: i32,
    pub y: i32,
    pub formType: Option<Rc<RefCell<FormType>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PaintableForm
impl crate::java::lang::JavaCycles::JavaTrace for PaintableForm {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.canvasStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rectangle, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.formType, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.canvasStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rectangle);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.formType);
    }
}

pub static mut PaintableForm_NULL_PAINTABLE_FORM: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());

impl PaintableForm {
    

    pub fn getNullPaintableForm() -> Option<Rc<RefCell<dyn PaintableFormDyn>>> {
        if match (&unsafe { PaintableForm_NULL_PAINTABLE_FORM.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *PaintableForm_NULL_PAINTABLE_FORM = crate::java::lang::JavaSelf::java_box_reference(PaintableForm::new({ let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, vec![None; (0) as usize], { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).BLACK.clone(); java_field }).clone(); java_argument }, { let java_argument = ({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone(); java_argument })) };
        }
        return { let erased = (unsafe { PaintableForm_NULL_PAINTABLE_FORM.clone() }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn PaintableFormDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::form::PaintableForm::PaintableForm>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn PaintableFormDyn>>) }) };
    }
    

    pub fn new_struct(mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(title, items, backgroundBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(title.clone(), items.clone(), backgroundBasicColor.clone(), foregroundBasicColor.clone());
        this.canvasStrings = CanvasStrings::getInstance();
        this.rectangle = crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_SINGLETON.with(Clone::clone).clone();
        this.formType = ({ let java_field = jcall!(FormTypeFactory::FormTypeFactory::getInstance()).NULL_FORM_TYPE.clone(); java_field }).clone();
        // super(...) is in the struct literal above
        { let java_arguments = (0,); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::setSelectedIndex(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
    }

    pub fn new(mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(title, items, backgroundBasicColor, foregroundBasicColor);
        this
    }
    

    // throws Exception
    pub fn init(&mut self, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut formType: Option<Rc<RefCell<FormType>>>) {
        self.rectangle = rectangle.clone();
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(self.rectangle).getPoint();
        self.x = { let java_value = (jcall!(point).getX()).clone(); java_value };
        self.y = { let java_value = (jcall!(point).getY()).clone(); java_value };
        self.formType = formType.clone();
    }
    

    pub fn getWidth(&mut self) -> i32 {
        return jcall!(self.rectangle).getWidth();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ABCustomForm::default_struct(),
            canvasStrings: None,
            rectangle: None,
            x: 0,
            y: 0,
            formType: None,
        }
    }
}
impl std::ops::Deref for PaintableForm {
    type Target = ABCustomForm;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PaintableForm {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait PaintableFormDyn: crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn {
    fn as_PaintableForm(&self) -> &PaintableForm;
    fn as_PaintableForm_mut(&mut self) -> &mut PaintableForm;
    fn init(&mut self, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut formType: Option<Rc<RefCell<FormType>>>) { PaintableForm::init(self.as_PaintableForm_mut(), rectangle, formType) }
}
impl PaintableFormDyn for PaintableForm {
    fn as_PaintableForm(&self) -> &PaintableForm { self }
    fn as_PaintableForm_mut(&mut self) -> &mut PaintableForm { self }
}

impl crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn for PaintableForm {
    fn as_ABCustomForm(&self) -> &crate::org::allbinary::graphics::form::ABCustomForm::ABCustomForm { &self.base }
    fn as_ABCustomForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::ABCustomForm::ABCustomForm { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for PaintableForm {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base.base.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base.base.base.base }
}
impl crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn for PaintableForm {
    fn as_CustomDisplayable(&self) -> &crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayable { &self.base.base.base.base }
    fn as_CustomDisplayable_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayable { &mut self.base.base.base.base }
    fn getWidth(&mut self) -> i32 { Self::getWidth(self) }
    fn hideNotify(&mut self) { crate::org::microemu::graphics::form::CustomForm::CustomForm::hideNotify(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self)) }
    fn keyPressed(&mut self, p1: i32) { crate::org::microemu::graphics::form::CustomForm::CustomForm::keyPressed(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1) }
    fn keyRepeated(&mut self, p1: i32) { crate::org::microemu::graphics::form::CustomScreen::CustomScreen::keyRepeated(crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn::as_CustomScreen_mut(self), p1) }
}
impl crate::org::microemu::graphics::form::CustomForm::CustomFormDyn for PaintableForm {
    fn as_CustomForm(&self) -> &crate::org::microemu::graphics::form::CustomForm::CustomForm { &self.base.base }
    fn as_CustomForm_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomForm::CustomForm { &mut self.base.base }
}
impl crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn for PaintableForm {
    fn as_CustomScreen(&self) -> &crate::org::microemu::graphics::form::CustomScreen::CustomScreen { &self.base.base.base }
    fn as_CustomScreen_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomScreen::CustomScreen { &mut self.base.base.base }
    fn traverse(&mut self, p1: i32, p2: i32, p3: i32) -> i32 { crate::org::microemu::graphics::form::CustomForm::CustomForm::traverse(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1, p2, p3) }
    fn paintContent(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) -> i32 { crate::org::microemu::graphics::form::CustomForm::CustomForm::paintContent(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for PaintableForm {
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::microemu::graphics::form::CustomScreen::CustomScreen::paint(crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn::as_CustomScreen_mut(self), p1) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


