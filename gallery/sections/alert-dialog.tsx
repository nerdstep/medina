import { Trash2 } from 'lucide-react'

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogMedia,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '../../ui/alert-dialog'
import { Button } from '../../ui/button'
import { Row } from '../parts'

export function AlertDialogSection() {
  return (
    <div>
      <p className="pb-2 text-sm text-muted-foreground">
        A question that has to be answered before anything else. Escape and Cancel close it, and a
        click outside doesn’t.
      </p>
      <Row label="Default">
        <AlertDialog>
          <AlertDialogTrigger render={<Button variant="outline" />}>Unpair…</AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Unpair from Naomi?</AlertDialogTitle>
              <AlertDialogDescription>
                Your messages stay on this computer. To chat again, you pair again.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction>Unpair</AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </Row>
      <Row label="Destructive">
        <AlertDialog>
          <AlertDialogTrigger render={<Button variant="outline" />}>Stop…</AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Stop Print Spooler?</AlertDialogTitle>
              <AlertDialogDescription>
                This also stops 2 processes it started. It ends right away, so anything it hasn’t
                saved is lost.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction variant="destructive">Stop</AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </Row>
      <Row label="Small, with media">
        <AlertDialog>
          <AlertDialogTrigger render={<Button variant="outline" />}>Delete…</AlertDialogTrigger>
          <AlertDialogContent size="sm">
            <AlertDialogHeader>
              <AlertDialogMedia>
                <Trash2 />
              </AlertDialogMedia>
              <AlertDialogTitle>Delete this recording?</AlertDialogTitle>
              <AlertDialogDescription>It can’t be brought back.</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction variant="destructive">Delete</AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </Row>
    </div>
  )
}
